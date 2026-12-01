<h1 align="center">Quiet</h1>

<p align="center">
  <b>又快又安靜的筆記，就放在你自己的電腦上。</b><br>
  以 Rust + GPUI 原生繪製的筆記應用程式：真實的資料夾、輸入 Markdown 即自動排版，筆記裡還有一塊白板。免費且開源。
</p>

<p align="center">
  <a href="README.md">English</a> · <a href="README.zh-CN.md">简体中文</a> · 繁體中文 · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a>
</p>

<p align="center">
  <a href="https://github.com/10166/quiet-md/releases/latest"><img src="https://img.shields.io/github/v/release/10166/quiet-md?label=release&color=2f6feb" alt="最新版本"></a>
  <a href="https://github.com/10166/quiet-md/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/10166/quiet-md/ci.yml?label=CI" alt="CI 狀態"></a>
  <img src="https://img.shields.io/badge/platform-macOS%20%7C%20Windows%20%7C%20Linux-lightgrey" alt="macOS、Windows 與 Linux">
  <img src="https://img.shields.io/badge/built%20with-Rust%20%2B%20GPUI-dea584?logo=rust" alt="以 Rust 與 GPUI 打造">
  <a href="LICENSE"><img src="https://img.shields.io/github/license/10166/quiet-md?color=green" alt="MIT 授權條款"></a>
  <img src="https://img.shields.io/badge/status-beta-orange" alt="Beta 測試版">
</p>

<p align="center">
  <a href="https://github.com/10166/quiet-md/releases/latest"><img src="docs/images/download-macos.svg" height="56" alt="下載 macOS 版"></a>
  &nbsp;
  <a href="https://github.com/10166/quiet-md/releases/latest"><img src="docs/images/download-windows.svg" height="56" alt="下載 Windows 版"></a>
  &nbsp;
  <a href="https://github.com/10166/quiet-md/releases/latest"><img src="docs/images/download-linux.svg" height="56" alt="下載 Linux 版"></a>
</p>

<p align="center">
  <a href="https://quiet.md/?lang=zh-Hant"><b>官方網站</b></a> ·
  <a href="#下載"><b>下載</b></a> ·
  <a href="#主要功能">主要功能</a> ·
  <a href="#效能表現">效能表現</a> ·
  <a href="CONTRIBUTING.md">參與貢獻</a>
</p>

<p align="center">
  <img src="docs/images/readme-home.webp" width="100%" alt="像素風草坡背景上的 Quiet：左側側邊欄列出資料夾，頂層資料夾頁將每個資料夾顯示成一疊附圖的筆記卡片。">
</p>

> [!NOTE]
> Quiet 目前處於 **beta 測試階段**，版本迭代相當迅速。如果你遇到臭蟲或有任何想法，歡迎[回報 Issue](https://github.com/10166/quiet-md/issues)，更歡迎直接送出 Pull Request。

## 為什麼選擇 Quiet

**📁 筆記就是一般檔案。** 不需要帳號，沒有雲端，預設不連網（以下除外：可選的更新檢查；應用程式和命令列工具 `quiet` 每天傳送一次匿名使用次數，只有計數，例如應用程式開了幾次，可在「設定 › 一般 › 匿名使用統計」關閉；白板第一次用到中日韓手寫字型、或者你選擇可下載的文件字型時，會下載對應的字型檔）。側邊欄裡的每個資料夾都是磁碟上真實的資料夾，每篇筆記都是以標題命名的檔案：Markdown 為 `.md`，富文字文件為 `.xml`。用 iCloud、Git 或任何同步工具都可以；哪天不再使用 Quiet，檔案也還留在原處。

**⚡ 原生，而且快。** 整個介面由 Rust 與 [GPUI](https://www.gpui.rs/) 直接以 GPU 繪製，不是 Electron，也不是網頁套殼。在一篇 100 萬字的筆記裡打字，每格畫面約 5 ms；120 Hz 螢幕給每格畫面的時間是 8.3 ms。

**✍️ 寫字與畫圖，在同一個地方。** 輸入 `#`、`-`、`[]` 或 `>`，Markdown 就會自動排版。文字說不清楚時，直接在筆記裡放一塊白板。富文字筆記以 Feishu（Lark）DocxXML 格式儲存，從 Feishu 或網頁貼上都能保留結構。

## 主要功能

### 書寫

<p align="center">
  <img src="docs/images/readme-write.webp" width="100%" alt="在 Quiet 開啟的一篇長筆記，包含標題、行內公式與一張離子濃度表。">
</p>

標題、清單、待辦事項、引文、提示框、分欄、可合併儲存格的表格、具語法醒目提示的程式碼、LaTeX 數學公式、圖片、附件與封面。邊寫邊用 Markdown 快速輸入，其餘的都在 `/` 選單裡。提及另一篇筆記即可建立連結，對方會列出反向引用。資料庫以單選、日期、數字、公式、查閱、關聯等欄位記錄資訊，檢視可以篩選、排序、分組，「筆記」欄的每一格都是一篇真實的筆記。「…」選單裡有專注模式、打字機模式和段落聚焦，「顯示」›「放大」只放大內文。

### 繪圖

<p align="center">
  <img src="docs/images/readme-board.webp" width="100%" alt="Quiet 裡的一塊白板：圖片與地圖排在一起，搭配手寫標註、方框與連接箭頭。">
</p>

白板移植自 Excalidraw：幾何圖形、始終相連的箭頭、手繪線條、文字、便利貼、畫框與圖片。可以放進筆記裡，也可以存成獨立的 `.excalidraw` 檔案，excalidraw.com 能直接開啟。用觸控式軌跡板雙指捏合即可縮放；一萬個圖形的白板依然流暢。

### 用真實的資料夾整理

側邊欄依頂層資料夾分組。打開一個資料夾，它的頁面會把子資料夾顯示成一疊紙，裡面有什麼一目了然；清單檢視可以依任一欄排序。電腦上的任何資料夾都能用「新增資料夾」加入，就地使用。把筆記拖到資料夾上稍候片刻，資料夾就會自動展開；資料夾裡還能再放資料夾，頁面和資料夾也能移到另一個頂層資料夾，每次移動都能復原。筆記可以釘選到側邊欄最上方；點搜尋圖示或按 `⌘ J` 搜尋所有標題與內文，在筆記裡尋找與取代，也可以使用規則運算式。刪除的筆記會先移到垃圾桶，保留幾天由你決定。單獨開啟的 Markdown 檔案在自己的視窗裡就地編輯。

### 帶上舊筆記

「從其他應用程式匯入…」（在「檔案」選單裡）會找到這台電腦上的 Obsidian、Logseq、iA Writer、Typora 筆記庫與思源筆記工作空間並複製進來，原始檔案不會被更動。Obsidian 的 `[[雙向連結]]` 照樣能用，點一下就會開啟它指向的筆記。之後也可以把 Markdown 檔案和資料夾拖到資料夾頁，或直接拖進側邊欄的某個資料夾。筆記也能匯出為 Markdown 或 PDF，或直接列印。

### 還有更多

- **版本紀錄**：每篇筆記在儲存時都會留下快照（預設 20 版，最多 30 版）。點開任一版就能在原處看到改了什麼，一鍵還原，也能為它命名。
- **快速筆記**：在 macOS 上，全域快速鍵（預設 `⌥ Space`）會在任何應用程式上方開啟一個小筆記視窗。
- **外觀**：內建 Craft、Feishu、Notion 與 Obsidian 四套樣式，每套皆有深色版本，也可以用 CSS 自行撰寫（見 [docs/THEMES.md](docs/THEMES.md)）。介面字型與文件字型都能選擇。
- **快速鍵**：按下 `⌘ /` 檢視所有快速鍵，每一組都能重新設定，也能清除。在 Windows 與 Linux 上，以 Ctrl 對應 ⌘、Alt 對應 ⌥。
- **命令列與 Agent**：隨應用程式附帶的命令列工具 `quiet` 讓 Claude Code、Codex 等 AI Agent 讀寫你的文件庫，和你用的是同一個引擎。「設定 › Agent」提供一句話傳給 Agent，它會自己安裝好；macOS 上一鍵安裝命令列工具。詳見[英文 README](README.md#work-with-agents)。
- **語言**：英文、簡體中文、繁體中文、日文、韓文、西班牙文、法文、阿拉伯文與土耳其文。阿拉伯文會正確連寫，由右至左排列。
- **清理**：「設定 › 文件」能找出不再有任何筆記使用的圖片與檔案，確認後才會移出。
- **更新**：新版本在應用程式內安裝，安裝前會驗證簽章。自動檢查可以關閉。

## 路線圖

- [x] 富文字文件：標題、清單、提示框、表格、分欄、程式碼、數學公式、圖片與附件
- [x] Markdown 檔案，就地開啟、就地編輯
- [x] 白板：手繪風格的圖解與草圖，可以放進筆記，也可以獨立存在
- [x] 就地開啟任何資料夾，在側邊欄裡並排顯示
- [x] 從 Obsidian、Logseq、思源筆記、Typora、iA Writer 與任何 Markdown 資料夾匯入
- [x] 寫作模式：專注模式、打字機模式和段落聚焦
- [x] 主題、深色模式與九種介面語言
- [x] 給 AI Agent 使用的 `quiet` 命令列工具與 skill
- [ ] 資料庫（進行中）
- [ ] Mermaid 圖表（進行中）
- [ ] 行動裝置：iPhone、iPad 與 Android（進行中）
- [ ] 跨裝置同步（進行中）
- [ ] 文件屬性
- [ ] 網頁剪輯

## 下載

<p align="center">
  <a href="https://github.com/10166/quiet-md/releases/latest"><img src="docs/images/download-macos.svg" height="56" alt="下載 macOS 版"></a>
  &nbsp;
  <a href="https://github.com/10166/quiet-md/releases/latest"><img src="docs/images/download-windows.svg" height="56" alt="下載 Windows 版"></a>
  &nbsp;
  <a href="https://github.com/10166/quiet-md/releases/latest"><img src="docs/images/download-linux.svg" height="56" alt="下載 Linux 版"></a>
</p>

| 平台 | 安裝套件 | 系統需求 |
|---|---|---|
| **macOS**（Apple Silicon） | [quiet-md-macos-arm64.dmg](https://github.com/10166/quiet-md/releases/latest) | macOS 13 以上版本 |
| **Windows**（x64） | [quiet-md-windows-x64-setup.exe](https://github.com/10166/quiet-md/releases/latest) | Windows 10 1809 以上版本 |
| **Linux**（x86_64，實驗性） | [quiet-md-x86_64.AppImage](https://github.com/10166/quiet-md/releases/latest) | glibc 2.35 以上版本（Ubuntu 22.04 及更新版本） |
| **macOS**（Intel） | [quiet-md-macos-x86_64.dmg](https://github.com/10166/quiet-md/releases/latest) | macOS 13 以上版本 |

- **macOS**：打開 `.dmg`，將 Quiet 拖到旁邊的「應用程式」捷徑上，再從「應用程式」打開。應用程式與磁碟映像都已完成 Apple 簽章與公證。Releases 頁面上的 `.zip` 是同一個應用程式，供應用程式內更新下載。
- **Windows**：執行安裝程式，預設僅為目前使用者安裝，解除安裝時絕不會刪除你的筆記。若首次啟動出現 SmartScreen 提示，請點選**其他資訊 → 仍要執行**。
- **Linux**（實驗性）：執行 `chmod +x quiet-md-*.AppImage` 後即可啟動，若系統未安裝 FUSE 則加上 `--appimage-extract-and-run` 參數。AppImage 0.1.10 以上版本支援應用程式內更新，較舊的 Linux 版本需手動重新安裝一次，目前已在 Wayland 環境下的 Omarchy 完成互動實測，詳情請參閱 [Linux 說明](CONTRIBUTING.md#linux-experimental)。

你也可以前往 [quiet.md](https://quiet.md/?lang=zh-Hant) 官方網站下載，所有發行版本與對應的 SHA-256 雜湊值皆公布於 [GitHub Releases](https://github.com/10166/quiet-md/releases)。

首次啟動會直接開啟「文件」裡的 **Quiet Notes** 資料夾（先前版本建過 `Quiet.md` 資料夾的，就沿用它），裡面附有一份 **Getting started** 入門指南，帶你在十分鐘內逛完主要功能，且絕不會覆寫任何既有筆記。其他資料夾或其他應用程式裡的筆記，隨時都能從「檔案」選單加入或匯入。

## 效能表現

在包含 **100 萬字**與 549 個章節的混合內容文件中，連續執行 100 次操作的單格畫面處理耗時如下：

| 操作項目 | P50 | P95 |
|---|---:|---:|
| ⌨️ 打字輸入 | **5.06 ms** | 5.78 ms |
| ⌫ 倒退刪除 | **4.99 ms** | 5.55 ms |
| 🖱️ 畫面捲動 | **2.08 ms** | 4.14 ms |

120 Hz 螢幕每一格畫面的時間預算為 8.3 ms，即使面對百萬字長文的 P95 峰值，依然保有充裕餘裕。

| | |
|---|---|
| macOS 下載大小 | ~18 MB |
| Windows 安裝檔 | ~14 MB |
| 執行時期環境 | 無 WebView、無 Electron、無背景常駐服務 |

<sub>測試環境：Apple M5 Pro / 48 GiB，macOS 26.5，release 建置版本。測試方法與重現腳本請見 [docs/PERFORMANCE.md](docs/PERFORMANCE.md)。</sub>

## 參與貢獻

感謝每一位協助打造 Quiet 的貢獻者。歡迎提交 Issue 與 Pull Request，建置流程、測試方式與程式碼規範請參閱 [CONTRIBUTING.md](CONTRIBUTING.md)。

[![Contributors](https://raw.githubusercontent.com/10166/quiet-md/contributors-assets/docs/images/contributors.svg?v=1)](https://github.com/10166/quiet-md/graphs/contributors)

## 交流群

微信使用者可以掃描下方 QR Code，加入 Quiet 使用者群組。Discord 社群也即將推出。

<img src="docs/images/wechat-group.webp" alt="微信使用者群組" width="200">

## 近期更新

- **0.2.1**（12 月 1 日）：應用程式改名為 Quiet，大型文件庫更省記憶體、更流暢，並修正了 0.2.0 之後大家回報的問題。
  - **改名 Quiet**：macOS 上是 Quiet.app，quiet.md 是官網。應用程式內更新會把舊的 quiet.md.app 換成 Quiet.app，舊的那份移到垃圾桶；Windows 的捷徑改名，安裝位置不變。文件庫、設定和 `quiet` 命令列都不受影響。
  - **更省記憶體、更流暢**：1.5 萬篇筆記的大型文件庫開兩個視窗，記憶體從約 935 MB 降到約 330 MB。閒置時 CPU 不再被佔用，資料夾頁面的清單只繪製看得見的列；滑過資料夾卡片、開啟頁面、切換視窗和開啟大型資料庫都更快。
  - **編輯**：從內文左右兩側的空白處按住拖曳，可以框選多個區塊；按住 ⌘ 捲動滾輪或在觸控板上捏合，可以縮放內文（Windows 和 Linux 上是 Ctrl+滾輪）；`/` 選單在中文輸入法還沒送出時就開始篩選，也認得拼音，輸入 `/biao` 就能找到「表格」。
  - **複製貼上**：複製的內容在三個平台上都帶格式，貼到飛書、Word、瀏覽器會保留格式；單獨複製的一張圖片可以直接貼進豆包、WorkBuddy、微信和飛書的輸入框。
  - **Markdown**：註腳和 `> [!tip]` 這類提示區塊能正常顯示，並原樣儲存；Obsidian 帶 `|寬度` 的圖片能顯示；表格設定過的欄寬重新開啟後仍保留；Obsidian 風格的檔案裡不再多出空行。
  - **資料夾與側邊欄**：釘選項目和頂層資料夾可以拖曳排序；標題依 Finder 的方式排序（「第 2 章」排在「第 10 章」前面）；點開一項不會讓清單當場重新排列；在 Finder 裡新增或清空的資料夾會顯示出來；資料夾的選單裡有「在新視窗中開啟」。
  - **安全性**：連結只用瀏覽器、郵件或 VS Code 開啟；表格附件只開啟文件庫裡的檔案，可執行的附件（應用程式、指令碼、安裝程式）改為在 Finder 中顯示。
  - **其他修正**：外部程式改寫文件前會先存一個版本，可以找回（#488）；中文輸入法組字時刪空內容不再當機（#505）；沒調過寬度的表格跟隨內文寬度（#485）。
- **0.2.0**（11 月 28 日）：資料夾成為最上層，不再有獨立的首頁；介面改用參照 shadcn/ui 的統一設計系統；資料庫正式開放；新增專注、打字機和段落聚焦三種寫作模式；能讓 AI Agent 使用的命令列工具 `quiet`；更清晰的深色模式；文件庫升級到 FORMAT 6。
- **0.1.18**（11 月 24 日）：側邊欄可以同時開啟多個資料夾，每個資料夾自成一節，有自己的垃圾桶、版本紀錄與文件主題，可以重新命名或移除。文件下面可以新增子文件，移動、重新命名時會一起移動。內文、游標處與表格儲存格有了右鍵選單。Mermaid 程式碼區塊直接顯示為圖表（macOS 與 Windows），可以切回程式碼。指向檔案的相對連結可以點擊開啟，檔案移動後自動更新。選取的文字可以一鍵轉為行內公式。中文輸入法打出的全形標記（＃、－、＞ 等）同樣能觸發 Markdown，並可在設定裡開啟中文與英文之間自動加空格。搜尋結果直接開啟到內文命中的位置。外觀上新增內文字體大小，主題可以設定標題、粗體與斜體的顏色，資料夾樹有了縮排參考線。新增繁體中文介面。尋找與取代支援規則運算式。Obsidian 的 `[[雙向連結]]` 可以點擊跳轉。新增土耳其文介面，阿拉伯文由右至左排版。可以選擇介面字型與文件字型，清理沒有筆記使用的圖片和檔案。文件很多時搜尋不再卡頓，批次刪除更快。新增「退格鍵回到標題」開關；Windows 與 Linux 上「複製為 Markdown」改為 Ctrl+Shift+M。資料表有了版本紀錄，可以從 CSV 建立；選取儲存格後直接輸入即可取代內容，並修正了 Windows 上點擊儲存格後無法輸入的問題。偏好設定與快速鍵改為保存在本機，不再透過雲端同步在裝置之間同步；自訂主題照常同步。修正在全形或不換行空格後輸入空格觸發自動連結時可能當機的問題。
- **0.1.17**（11 月 20 日）：評論與其他多行輸入框的修正。過長的評論、回覆與公式輸入框可在自己的範圍內捲動，輸入時自動跟隨游標，並嚴格裁切邊界，不再溢出遮擋下方按鈕；寬螢幕下，過長的回覆列表可獨立捲動。
- **0.1.16**（11 月 20 日）：「設定 › AI」可開啟只監聽本機的 MCP 服務，讓 AI 助理搜尋筆記並逐區塊編輯。每次編輯前都會先保存版本，並可用 ⌘Z 還原。雲端同步預設以電腦的名稱作為裝置名稱。
- **0.1.15**（11 月 20 日）：文件評論：對選取的文字（⌘⌥M）或整個段落加入評論，可回覆並標記為已解決；寬螢幕時在段落旁顯示浮動評論卡片，窄螢幕時則展開評論側欄。SVG：本機、遠端與內嵌的 SVG 圖片都以清晰的向量呈現，包含燈箱、首頁卡片與白板；SVG 程式碼區塊可即時預覽並切換原始碼。
- **0.1.14**（11 月 20 日）：資料表：獨立或嵌入筆記的資料表，支援公式、篩選、群組、關聯與 CSV 匯入匯出；可掛載本機資料夾。雲端同步：自架同步伺服器、離線續傳、區塊級三向合併與可選的端對端加密；支援閒置同步間隔、儲存空間用量與全新的管理後台。應用程式內更新改由這個專案的 GitHub Releases（10166/quiet-md）發佈。
- **0.1.13**（11 月 17 日）：新增白板（移植自 Excalidraw），可作為筆記內嵌區塊或獨立 `.excalidraw` 檔案使用，容納 10,000 個圖形依然流暢；每篇筆記皆支援版本紀錄（… › 版本紀錄）；新增法文與阿拉伯文介面；支援複製為 Markdown、複製檔案路徑，並可於「設定」切換文件庫資料夾；貼上的網頁圖片會自動存入文件庫；降低多圖頁面的記憶體用量並提升側邊欄捲動順暢度。
- **0.1.12**（11 月 14 日）：可從 Finder 或側邊欄「本機檔案」將檔案直接拖入資料夾或插入列與列之間，整頁皆可作為拖放目標；重新設計圓角首頁卡片、新增「在 Finder 中開啟」選單、麵包屑導覽自「我的文件」起算、限制最小視窗寬度以保留筆記空間，並在全螢幕模式下改用實心側邊欄；修正於資料夾內建立文件時的卡頓問題。
- **0.1.11**（11 月 13 日）：文件庫改用真實磁碟資料夾並以標題命名檔案，舊版文件庫會自動遷移並保留備份；全新首次啟動流程可設定介面語言、文件庫位置與快速筆記快速鍵，並從 Obsidian 等 Markdown 軟體匯入筆記；新增日文、西班牙文與韓文介面；支援 Markdown 區塊數學公式與記憶上次閱讀位置；加快啟動速度並降低記憶體耗用。
- **0.1.10**（11 月 10 日）：可從「新增」選單選擇文件類型、寬表格支援水平捲動、保留 Markdown 表格欄位對齊設定，並在長輸入欄中維持游標可見。
- **0.1.9**（11 月 8 日）：修正 macOS 上 `Cmd+Q` 失效、Windows 視窗控制按鈕無回應，以及選取範圍被螢光筆底色遮蓋的問題。
- **0.1.8**（11 月 9 日）：支援原位編輯本機 Markdown 檔案、匯入資料夾時保留 `.md` 格式，並以拖曳與復原管理多層巢狀資料夾。降低圖片與預覽記憶體用量，改善表格欄寬調整與選單細節，首次啟動自動選用支援的系統語言，並提供實驗性 Linux AppImage 封裝檔。
- **0.1.7**（11 月 6 日）：強化多視窗儲存安全性、衝突復原與磁碟寫入保護；限制匯出檔案存取範圍；匯出 Markdown 時保留行內附件；修正 Windows 小狼毫輸入法刪除中文字元的問題。
- **0.1.6**（11 月 6 日）：提升視窗切換與打字順暢度、加寬表格、連續打字時定期自動儲存，並在 macOS 新增 `Option+Space` 全域快速筆記；Windows 版新增貼上圖片、匯出 PDF 與列印功能，並修正逐詞刪除行為。
- **0.1.5**（11 月 5 日）：應用程式正式定名為 Quiet.md，既有文件庫與筆記保留在原處。
  - 可在首頁一次選取多份文件，批次建立副本、移動或刪除。
  - 一鍵清空資源回收桶；方向鍵可瀏覽插入選單圖示；刪光所有文件後不再自動建立空白文件。
  - 應用程式內更新完成後，側邊欄會顯示一次新版本更新摘要。
  - Windows 版快速鍵與內建指南改顯示 Ctrl / Alt，啟動失敗時會顯示原因並留下紀錄檔。
- **0.1.4**（11 月 5 日）：
  - 應用程式內更新：有新版本時側邊欄頂部會出現**更新**按鈕，下載後自動驗證數位簽章，儲存開啟中的文件並重新啟動即可完成安裝；可於**設定 › 一般**關閉自動檢查，檢查時僅抓取版本清單而不傳送任何資料（0.1.3 以前版本需手動下載安裝一次 0.1.4）。
  - 深色模式：可於**設定 › 外觀**選擇跟隨系統、淺色或深色，內建與自訂主題皆具備深色外觀，匯出與列印則維持淺色。
- **0.1.3**（11 月 4 日）：修正 macOS 深色模式下側邊欄文字難以閱讀的問題。
- **0.1.2**（11 月 4 日）：補齊標準 macOS 選單與快速鍵（隱藏、最小化、縮放、全螢幕），關閉最後一個視窗後點選 Dock 圖示可重新開啟視窗，並修正部分中文字形渲染錯誤。
- **0.1.1**（11 月 3 日）：首個 Windows x64 發行版，預設安裝於目前使用者目錄，解除安裝時保留筆記，並打磨中英文介面與內建指南。

各版本完整更新紀錄請見 [Releases](https://github.com/10166/quiet-md/releases)。

## 授權條款

程式碼以 [MIT](LICENSE) 授權條款釋出，第三方程式碼、字型與素材清單詳列於 [THIRD_PARTY.md](THIRD_PARTY.md)。

以下項目不包含在 MIT 授權範圍內，建立衍生分支（Fork）時請自行替換：

- `assets/icons/` 目錄下的 82 個和 `assets/editor-icons/` 目錄下的 24 個 Nucleo 圖示受商業 Nucleo 授權保護，請勿單獨抽離或重新散佈。
- 「Quiet」名稱與應用程式圖示。

## Star History

<a href="https://www.star-history.com/#10166/quiet-md&type=date">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/svg?repos=10166/quiet-md&type=date&theme=dark" />
    <img alt="Star History Chart" src="https://api.star-history.com/svg?repos=10166/quiet-md&type=date" />
  </picture>
</a>
