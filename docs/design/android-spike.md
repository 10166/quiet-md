# Android 验证记录

日期 2026-12-05。对应 [mobile.md](mobile.md) 路线 A（GPUI 上移动端）在 Android 上的验证，结构照 [mobile-spike.md](mobile-spike.md)。设计和构建见 [android.md](android.md)，端到端测试记录见 [../testing/android-e2e.md](../testing/android-e2e.md)。

环境：
- Android 模拟器：Android 16（API 36），google_apis，arm64-v8a，无窗口运行，GPU 是 SwiftShader（软件 Vulkan）。
- 工具链：NDK 27.1.12297006，Rust 1.99.1，AGP 9.5.3，Gradle 9.9.3，JDK 17。
- release 构建（`packaging/android/build-rust.sh`）。
- 测试文档库在 App 自己的私有目录里，云同步连 staging，用 `test:` 测试登录。
- 截图在 [android-spike/](android-spike/)。

**结论：路线可以确认。** 整个应用不改架构，就能跑在 Android 上：
- GPUI 的 Android 后端用 holool/gpui_android，接在我们 vendor 的同一份 GPUI 上；
- 外面套一个薄的 Kotlin 外壳（`QuietActivity`）。

编辑、中文输入、自动保存、云同步、离线恢复都能用。跑的过程中暴露的平台层问题都已修好，见第 2 节。没有需要换路线的阻塞。

## 1. 跑起来

| 步骤 | 结果 |
|---|---|
| gpui_android 接到 vendor 的 GPUI（rev `e2f00a41`） | 通过。上游是 holool 的 GPUI 分支，改成路径依赖 `vendor/zed/crates`，后端代码不用改 |
| 整个应用编成 `aarch64-linux-android` | 通过。`gpui_platform` 在 Android 上换成 `gpui_android`。keyring 4.2 在 Android 上 `Entry::new` 总是报错，改用 keyring-core + android-native-keyring-store（Android Keystore） |
| 应用作为共享库被 Activity 加载 | 通过。根 crate 是 bin，rustc 不让它同时出 cdylib，就用 `-C link-arg=-shared` 把 bin 链成 `libquiet_md.so`，导出 `Java_*`；页大小按 16 KB 对齐 |
| 首次启动 | 通过：登录页、图标、启动画面、状态栏和安全区都正确（`01-sign-in.png`） |
| 字体 | 原来不通过，**加 vendor 补丁 0064 后通过**。cosmic-text 在 Android 上原本一个字体都不认识，中文全是方块。现在读系统字体，按 fonts.xml 的顺序回退，中文用系统语言对应的 Noto Sans CJK |

为了跑起来改的地方：

| 位置 | 改动 |
|---|---|
| `build.rs`、`crates/core/build.rs` | 新增 `cfg(mobile)`（ios 或 android），手机和平板共用的分支都改用它 |
| `src/android.rs` | JNI 入口 `start`：把 App 私有目录设成 HOME、TMPDIR，会话存进 Keystore，设备名，然后跑和桌面同一个 `main` |
| `packaging/android/` | Gradle 工程、`QuietActivity`、图标和启动画面、构建和签名脚本 |
| `vendor/gpui_android/` | 本地改动见它的 README.md，每处标 `quiet.md:` |

## 2. 风险点

| 检查 | 结果 | 说明 |
|---|---|---|
| 中文输入（组字） | **通过** | 拼音组字时直接显示在正文里并带下划线，选候选后原地替换，上屏正确（`05`–`07`）。模拟器上的 Gboard 拼音装不上语言包（没有 Google 账号），所以用调试版的测试输入法驱动同一套 InputConnection 调用（setComposingText、commitText），和真输入法走的路径一样。真机上的拼音、手写要用户在手机上补测 |
| 软键盘的输入类型 | 原来不通过，**已修** | GPUI 默认的输入配置是关闭建议，后端据此带上 `TYPE_TEXT_FLAG_NO_SUGGESTIONS`。好几个中日韩输入法会把这种输入框当成不组字的字段，直接打出字母。现在不再带这个标志 |
| 软键盘回车 | 原来不通过，**已修** | Gboard 把回车当成文字 `"\n"` 提交，原来被吞掉。现在当成 Enter 键，能分块（`04-return-splits.png`）。iOS 的补丁 0040 也是这样处理的 |
| 点标题 | 原来不通过，**已修** | 手机上标题上方只留 20 px，「添加图标 / 添加封面」这两个靠悬停显示的透明按钮正好盖在标题上，点标题会打开封面选择器。iPhone 上也有这个问题。现在触摸设备上，这一行只在标题有光标时显示，单独占一行（`03`） |
| 返回键和返回手势 | 原来不通过，**已修** | 原来返回键直接结束整个应用。现在按这个顺序处理：<br>1. 收起键盘；<br>2. 关掉 Esc 能关的东西：编辑器的菜单、选择器、触摸编辑菜单、块选择，窗口里的对话框、菜单；<br>3. 收起抽屉；<br>4. 返回上一级页面；<br>5. 在顶层时把应用退到后台，不结束进程，和 Android 12 以后系统自带应用的做法一样 |
| 自动保存 | 通过 | 改动写回 DocxXML，强制结束后重开还在（`02`） |
| 滚动和惯性 | 通过 | 400 段的文档甩动一下，从第 6 段滑到第 52 段（`11-fling-inertia.png`）。这是软件渲染，帧率要在真机上量 |
| 键盘避让 | 通过 | 点屏幕下方的行，键盘弹起后光标仍在可见处，在键盘工具栏上方（`12`） |
| 长按 | 通过 | 光标落在长按的位置，弹出「粘贴 / 选择 / 全选」（`13`） |
| 深色模式 | 通过 | 跟系统实时切换，状态栏图标颜色也跟着变（`09`） |
| 云同步 | 通过 | 详见 [android-e2e.md](../testing/android-e2e.md)：<br>- 手机 → 云 → 电脑、电脑 → 手机：约 9 秒内到达；<br>- 离线时两边分别修改，恢复网络后都合并，没有冲突副本；<br>- 清空 App 数据重新登录，文件夹自己拉下来（`14`） |
| 离线重试 | 原来不通过，**已修** | 见下面「顺带修掉的问题」第 1 条 |
| 登录状态 | 通过 | 令牌存在 Keystore 加密的存储里，配置文件里没有。重启后仍是登录状态（`10`） |
| 用 Google 登录 | 部分通过 | 系统账号面板（Credential Manager）能打开，没有账号时进入系统的「添加账号」流程，取消后干净地回到登录页。用真实账号走完一遍，要用户在手机上做。没有 Google Play 服务，或账号面板拿不到可用账号时，改走浏览器 + 本机回调（和桌面相同） |
| 文件选择 | 新增，通过 | 用系统的文档选择器（Storage Access Framework）：<br>- 导入 Markdown（`15`）；<br>- 导出 Markdown，另存到「下载」；<br>- 分享文档到其他 App（`16`）。<br>iOS 目前还没有文件选择器 |
| 对话框宽度 | 原来不通过，**已修** | 对话框固定 448 / 512 / 720 px，比手机屏幕宽，按钮被裁掉。现在照 shadcn 的 `max-w-[calc(100%-2rem)]`，最宽为窗口宽减 32（`17`）。iPhone 也受益 |

顺带修掉的问题（其他平台也受益）：

- **Linux 和 Android 上同步每 1.5 秒跑一次，停不下来。** 原因：
  - inotify 会把「文件被打开」也报成事件；
  - 同步自己读文件，就被当成有改动，1.5 秒后又同步。

  在线时白白耗电和流量，离线时每 1.5 秒报一次错。现在只把「写完关闭」算作改动（`src/cloud/runtime.rs`）。
- **Android 恢复网络后可能要等几分钟才同步。** 离线越久重试间隔越长，最长 5 分钟。现在系统一报告网络恢复（ConnectivityManager），就立即同步，实测恢复网络后 4 秒传上去。

## 3. 和 iOS 的对比

| 项 | Android | iOS |
|---|---|---|
| 编辑、中文输入、自动保存 | ✓ | ✓ |
| 云同步、离线恢复 | ✓ | ✓ |
| 登录 | Google（系统账号面板，浏览器兜底）、Apple（浏览器） | Apple（系统面板）、Google |
| 分享 | ✓（系统分享面板） | ✓ |
| 导入导出（文件选择器） | ✓ | 未做 |
| 返回 | 系统返回键 / 手势 | 左缘轻扫 |
| 分发 | 签名 APK（GitHub Release、download.quiet.md）；Google Play 待开发者账号 | TestFlight |

## 4. 包体积

`--profile dist`（fat LTO，去符号），arm64-v8a：

| | Android | iOS（参照） |
|---|---|---|
| 原生库 | 54.3 MB（gzip 后 25.0 MB） | 31.9 MB |
| 安装包 | 64.3 MB | 约 15 MB |

安装包里的原生库不压缩（Android 6 起的默认，直接从 APK 映射、免解压，也是 16 KB 对齐的前提），所以下载体积约等于原生库加资源。改成压缩存放（`useLegacyPackaging`）下载能降到 35 MB 左右，代价是安装时多解压出一份；等真机和用户反馈再定。

## 5. 待真机

- 帧率、内存、发热。
- 真机上的拼音、五笔和手写输入：Gboard、搜狗、百度、系统自带输入法。
- 用真实 Google 账号走一遍系统账号面板登录。
- 没有 Google Play 服务的国产手机：确认浏览器登录能回到 App。

## 6. 复现

```sh
rustup target add aarch64-linux-android
packaging/android/build-rust.sh                      # 编出 libquiet_md.so 放进 jniLibs（release）
(cd packaging/android && ./gradlew assembleDebug)    # 调试版 APK
adb install -r packaging/android/app/build/outputs/apk/debug/app-debug.apk
```

调试版启动时可以用 `--es env` 传环境变量，例如连 staging 并用测试登录，写法见 [android-e2e.md](../testing/android-e2e.md)。
