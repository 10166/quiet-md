//! 更新日志: after an update, a quiet card at the foot of the sidebar lists
//! what this version changed, once. The notes are compiled in (no network);
//! a new library (first launch) never sees it.
use std::sync::atomic::{AtomicBool, Ordering};

use gpui::prelude::*;
use gpui::{div, linear_color_stop, linear_gradient, px, relative, AnyElement, ClickEvent, FontWeight, ScrollHandle, Window, App};

use crate::design::{Button, ButtonSize, Card};
use crate::theme::Theme;

const VERSION: &str = env!("CARGO_PKG_VERSION");
/// 0.1.11's first note; a library moved this launch says it with its counts instead.
const REAL_FOLDERS: &str = "文档库改为真实文件夹，以标题命名，和侧栏一致";

/// Each version's notes: (version, [(中文, English)]). Only the running
/// version's are shown; a version without notes shows nothing.
const NOTES: &[(&str, &[(&str, &str)])] = &[
    ("0.2.0", &[
        ("侧栏按顶层文件夹分组，文件夹页就是起点；标题栏按钮重新排列", "The sidebar groups your top-level folders, each folder's page is where you start, and the header buttons are rearranged"),
        ("数据库正式开放：从新建菜单、/ 菜单或 CSV 新建", "Databases are here: make one from the New menu, the / menu or a CSV file"),
        ("「…」菜单里新增专注模式、打字机模式和段落聚焦", "Focus Mode, Typewriter Mode and Paragraph Focus in the … menu"),
        ("「显示」› 放大 / 缩小只缩放正文，正文字号可以自定义", "View › Zoom In / Out scale the note's text only; Text size takes a custom size"),
        ("命令行工具 quiet 和设置 › 连接 Agent，让 AI Agent 读写文档库", "The quiet command-line tool and Settings › Agent Connector let AI agents work in your library"),
        ("深色模式更清晰，可以在「显示」菜单里切换", "Clearer dark mode, switched from the View menu"),
        ("全新的菜单、按钮、滚动条和图标", "New menus, buttons, scrollbars and icons"),
        ("回收站可以设置几天后自动删除", "Choose how many days the Trash keeps deleted pages"),
        ("页面和文件夹可以移到另一个顶层文件夹；收藏并入置顶", "Move pages and folders into another top-level folder; Favorites fold into Pinned"),
        ("Windows 和 Linux 上粘贴保留格式；快捷键可以清除", "Pasting keeps formatting on Windows and Linux; any shortcut can be cleared"),
        ("导入思源笔记；子文档、窗口保持在最前、中英文自动空格", "Import from SiYuan; child pages, Keep Window on Top, spaces between Chinese and English"),
    ]),
    // Upstream's notes for its 0.1.14, merged in after this fork's 0.1.17: the release that
    // carries them shows them.
    ("0.1.18", &[
        ("查找替换支持正则表达式", "Find and replace supports regular expressions"),
        ("Obsidian 的 [[双链]] 可以点击打开对应的笔记", "Obsidian [[wikilinks]] open the note they point to"),
        ("新增土耳其语界面，阿拉伯语从右往左排版", "Turkish interface; Arabic lays out right to left"),
        ("设置里可以选择界面字体和文档字体", "Choose the interface and document fonts in Settings"),
        ("文档字体可选霞鹜文楷和朱雀仿宋，选中时才下载；画板的手写字体也在第一次用到时下载", "LXGW WenKai and Zhuque Fangsong can be the document font, downloaded when you pick them; the board's handwriting font downloads the first time a board needs it"),
        ("字体列表按类别分组，可以搜索，悬停即预览，支持收藏和最近使用", "Font lists are grouped by kind, searchable, preview on hover, and keep favorites and recent picks"),
        ("设置 › 文档库可以清理没有笔记用到的图片和文件", "Settings › Documents clears out images and files no note uses"),
        ("新增「退格键回到标题」开关（设置 › 通用）", "New setting: Backspace returns to title (Settings › General)"),
        ("文档很多时搜索不再卡顿，批量删除和清空回收站更快", "Search keeps up with large libraries; deleting many notes and emptying the Trash are faster"),
        ("Windows 和 Linux：复制为 Markdown 改为 Ctrl+Shift+M", "Windows and Linux: Copy as Markdown is now Ctrl+Shift+M"),
        ("「…」菜单直接列出全部选项，阅读模式和显示引用列表改为开关", "The … menu lists every item directly; Reading mode and Show references are switches"),
        ("画板支持触控板双指缩放；窗口变窄时收起的侧栏，放宽后自动展开", "Pinch to zoom boards on a trackpad; a sidebar hidden by a narrow window comes back when it widens"),
        ("修复切换文档卡顿、代码块折叠不保存、画板选背景色时崩溃和深色模式下按钮看不清", "Fix lag when switching documents, code block folds not saving, a crash in the board's background picker, and hard-to-read buttons in dark mode"),
        // What upstream merged after it wrote the notes above. Chinese and English, like this fork's own notes.
        ("侧栏可以同时打开多个文件夹，每个文件夹有自己的回收站、历史版本和文档主题", "Several folders open side by side in the sidebar, each with its own Trash, version history and document theme"),
        ("文档下面可以新建子文档，移动或重命名时一起走", "A document can have child pages; they move and are renamed with it"),
        ("正文、光标和表格单元格有了右键菜单", "Right-click menus for text, the caret and table cells"),
        ("Mermaid 代码块直接显示为图表（macOS 和 Windows），可以切回代码", "Mermaid code blocks show their diagram (macOS and Windows), with a switch back to the code"),
        ("指向文件的相对链接可以点击打开，文件移动后自动更新", "Relative links to files open, and follow files that move"),
        ("选中的文字可以转为行内公式", "Selected text turns into an inline equation"),
        ("中文输入法打出的全角标记同样能触发 Markdown；设置 › 通用可以开启中英文之间自动加空格", "Full-width Markdown markers typed with a Chinese input method work; Settings › General can add spaces between Chinese and English"),
        ("搜索结果直接打开到正文命中的位置", "A search result found in the body opens the note at the match"),
        ("新增正文字号设置；主题可以设置标题、粗体和斜体的颜色；文件夹树有了缩进参考线", "A text size setting for the note; themes can set the heading, bold and italic colors; indent guides in the folder tree"),
        ("新增繁体中文界面", "Traditional Chinese interface"),
        ("数据表有了版本历史，可以从 CSV 新建；选中单元格后直接输入即可替换内容，并修复了 Windows 上点击单元格后无法输入的问题", "Data tables get version history and can be made from CSV files; typing on a selected cell replaces it, and a cell opened by a click takes keys on Windows again"),
        ("偏好设置和快捷键改为保存在本机，不再随云同步在设备间同步；自定义主题照常同步", "Preferences and shortcuts are now kept on this computer and no longer sync between devices; custom themes still do"),
        ("修复在全角或不换行空格后输入空格触发自动链接时可能崩溃的问题", "Fixed a crash when a space typed after a multi-byte whitespace character triggered an autolink"),
    ]),
    ("0.1.17", &[
        ("评论与多行输入框修复：超长评论、回复与公式输入支持内部滚动、自动跟随光标并严格裁剪边界，不再溢出遮挡底部按钮；宽屏浮动卡片长回复列表支持独立滚动", "Comments and multiline inputs: long comments, replies, and formula editors now scroll smoothly inside their bounds, keep the caret in view, and clip cleanly without overlapping buttons; long reply lists in floating margin cards scroll independently"),
    ]),
    ("0.1.16", &[
        ("AI 与本地 MCP 服务：在「设置 › AI」中可一键启用仅监听本机的 MCP Streamable HTTP 服务，支持 AI Agent 安全检索和块级编辑文档，写入前自动留存版本快照并支持 ⌘Z 撤销", "AI & local MCP server: enable the loopback-only MCP Streamable HTTP server in Settings › AI so AI agents can search and safely edit notes block-by-block with automatic pre-edit Version History snapshots and ⌘Z undo"),
        ("云同步改进：自动识别设备主机名作为默认设备名称", "Cloud sync: improved automatic default device name detection"),
    ]),
    ("0.1.15", &[
        ("文档评论：支持对选中文本（⌘⌥M）与整个段落添加评论、回复和标记已解决，宽屏右侧自动对齐显示浮动评论卡片，窄屏一键展开评论侧栏", "Document comments: comment on selected text (⌘⌥M) or whole blocks with replies and resolve status, floating margin cards aligned to paragraphs on wide screens, and a slide-out drawer on narrow screens"),
        ("SVG 渲染支持：支持本地、远程与内联 SVG 图片高清矢量渲染（含灯箱缩放旋转、首页卡片与白板），支持 SVG 代码块实时预览与源码切换", "SVG rendering: crisp vector rendering for local, remote, and inline SVG images (including lightbox, Home cards, and boards), plus live preview and source toggle for SVG code blocks"),
    ]),
    ("0.1.14", &[
        ("多维表格与本机文件夹：支持独立或页内嵌入数据表（公式、筛选、分组、关联与 CSV 导入导出），支持挂载本机文件夹", "Data tables and local folders: standalone or embedded tables with formulas, filters, grouping, links and CSV import/export, plus mounted local folders"),
        ("多端实时云同步：支持自托管同步服务端、离线续传、块级三路合并与可选端到端加密", "Multi-device cloud sync: self-hosted sync server, offline queue, block-level 3-way merge, and optional end-to-end encryption"),
        ("云同步支持空闲同步间隔、标签页导航、存储用量统计与全新管理后台界面", "Cloud sync adds idle sync intervals, tab navigation, storage usage stats, and a redesigned admin portal"),
        ("应用内自动更新切换至 10166/quiet-md GitHub Releases 通道", "In-app updates now use the 10166/quiet-md GitHub Releases channel"),
    ]),
    ("0.1.13", &[
        ("画板：在文档里插入，或直接打开 .excalidraw 文件", "Boards: add one to a note, or open .excalidraw files"),
        ("版本历史：「…」›「版本历史」查看以前保存的版本", "Version history: … › Version history shows earlier saves"),
        ("新增法语和阿拉伯语界面", "French and Arabic interfaces"),
        ("复制为 Markdown（⌘⇧C），侧栏可复制文件路径", "Copy as Markdown (⌘⇧C); copy a file's path from the sidebar"),
        ("设置 › 文档库可以更换文档库文件夹", "Settings › Documents can switch to another library folder"),
        ("从网页或飞书粘贴的图片会存进文档库，不再因链接过期失效", "Pasted web images are saved into the library, so they never expire"),
        ("大图页面更省内存，导入和删除在后台进行，侧栏滚动更顺", "Less memory on picture-heavy pages, imports and deletes in the background, smoother sidebar"),
    ]),
    ("0.1.12", &[
        ("把文件或「本机文件」直接拖进侧栏的文件夹或两行之间", "Drag files, or Files on this computer, into a sidebar folder or between rows"),
        ("拖入时整个页面都是放置区，导入前先确认", "The whole page is a drop target; importing into the sidebar asks first"),
        ("主页卡片改为连续圆角，悬停时有一圈灰色描边", "Home cards have squircle corners and a grey ring on hover"),
        ("主页和文件夹页的「…」可以在文件管理器中打开所在文件夹", "The … menu on Home and folder pages opens the folder in your file manager"),
        ("面包屑从「我的文档」开始，窄窗口时自动收起", "Breadcrumbs start at My documents and fold in a narrow window"),
        ("窗口最小宽度给文档区留足空间，全屏时侧栏不透明", "The window keeps room for the note; the sidebar is solid in full screen"),
        ("修复在文件夹里新建文档时可能卡死", "Fix a hang when creating a document in a folder"),
    ]),
    ("0.1.11", &[
        (REAL_FOLDERS, "The library is now real folders named by title, matching the sidebar"),
        ("全新的首次启动，可从 Obsidian、Typora 等导入笔记", "A new first launch that can bring notes from Obsidian, Typora and more"),
        ("「打开」就地编辑 Markdown，「导入」复制进文档库", "Open edits Markdown in place; Import copies into the library"),
        ("新增日语、西班牙语和韩语界面", "Japanese, Spanish, and Korean interfaces"),
        ("可设置网页搜索、链接浏览器、窗口背景和界面字号", "Set the web search site, link browser, window background, and interface size"),
        ("文档回到上次的阅读位置", "Documents reopen where you left off"),
        ("Markdown 支持块级公式和全角标点，表格列宽按内容调整", "Markdown: display math and full-width punctuation; table columns fit their content"),
        ("导入 Obsidian 的图片嵌入和 callout 提示块", "Import Obsidian picture embeds and callouts"),
        ("「打开上次使用的文档」快捷键可以修改", "The Open Last Document shortcut can be changed"),
        ("文档列表跨启动缓存，启动更快", "Faster launch: the document list is cached between launches"),
        ("新增原样粘贴（⌘⇧V / Ctrl+Shift+V）", "Paste as written (Cmd+Shift+V / Ctrl+Shift+V)"),
        ("图片更省内存，Markdown 内嵌图片可正常显示", "Pictures use less memory; images embedded in Markdown show"),
        ("代码块可横向滚动，拖选到边缘时自动滚动", "Code blocks scroll sideways; drag-selecting scrolls at the edge"),
        ("修复页面跳动、换行处光标、截图粘贴、输入框按词移动和 PDF 扩展名", "Fix page jumps, the caret at wrapped lines, pasting screenshots, moving by word in text fields, and the PDF file extension"),
        ("Windows：显卡设备丢失后不再崩溃", "Windows: no crash when the graphics device is lost"),
        ("更新只从官方地址经 HTTPS 下载", "Updates download only from the official site over HTTPS"),
    ]),
    ("0.1.10", &[
        ("Linux AppImage 支持应用内检查、下载并重启更新", "Check, download, and restart to update the Linux AppImage in the app"),
        ("新建菜单可选择文档、Markdown 或文件夹，快捷新建支持记住上次类型", "Choose Document, Markdown, or Folder from the New menu; quick creation can remember your last choice"),
        ("宽表格新增可拖动的横向滚动条", "Drag the horizontal scrollbar to navigate wide tables"),
        ("Markdown 表格支持按列对齐，并在保存时保留对齐方式", "Align Markdown table columns and preserve alignment when saving"),
        ("长输入框跟随光标滚动，修复链接等内容超出后看不到光标的问题", "Long input fields scroll with the caret, including link fields"),
        ("调整文件夹按钮对齐，改善新建文件夹后的命名体验", "Align folder buttons and improve naming newly created folders"),
    ]),
    ("0.1.9", &[
        ("macOS：修复 ⌘Q 无法退出的问题，保留退出前的保存检查", "macOS: fix Cmd+Q not quitting, while keeping save checks before exit"),
        ("Windows：修复关闭、最大化和最小化按钮无响应的问题", "Windows: fix unresponsive close, maximize, and minimize buttons"),
        ("修复带背景色的文字选中后看不到选区的问题", "Keep text selection visible over highlight colors"),
    ]),
    ("0.1.8", &[
        ("直接打开并编辑本机 Markdown 文件，导入时保留 .md 格式，支持导入文件夹和拖入文件", "Edit local Markdown files in place, keep imported files as .md, and import folders or drag files in"),
        ("首次启动按系统语言选择中文或英文，保留手动选择的语言", "Choose a supported system language on first launch and keep your manual language choice"),
        ("新增多级文件夹，支持创建、重命名、拖动整理和文件操作撤销", "Organize notes in nested folders: create, rename, drag to move, and undo file operations"),
        ("减少图片、文档预览和渲染缓存的内存占用", "Reduce memory used by images, document previews, and rendering caches"),
        ("调整表格列宽后保持页面位置，不再跳页", "Keep the page in place after resizing table columns"),
        ("Windows：移除侧栏重复的首页按钮", "Windows: remove the duplicate Home button in the sidebar"),
    ]),
    ("0.1.7", &[
        ("退出时检查所有窗口的保存状态，保存冲突支持重新载入和另存副本", "Check every window before quitting; reload or save a copy when saving fails"),
        ("退出时无法保存的内容会保留为恢复副本，下次启动恢复", "Preserve unsaved work as recovery copies when quitting and restore it on next launch"),
        ("Markdown 导出保留行内附件的链接和文件", "Markdown exports include inline attachment links and files"),
        ("导出限制本地文件的读取范围和大小，写盘失败时更可靠", "Safer local-file exports and more reliable handling of write failures"),
        ("Windows：修复小狼毫退格多删字符、回车多换行", "Windows: fix extra deletion and newlines when using the Weasel input method"),
    ]),
    ("0.1.6", &[
        ("点击空白或切回窗口后可以继续输入，回到应用时更流畅", "Keep typing after clicking blank space or returning to a window; faster library refresh"),
        ("宽表格可延伸至页边，竖向滚动不再带动表格横移", "Wide tables use the page margins and stay still during vertical scrolling"),
        ("持续输入时也会及时保存，输入时隐藏块手柄", "Save regularly during continuous typing and hide block handles while writing"),
        ("macOS：全局快速笔记默认快捷键改为 ⌥ Space", "macOS: the default global quick-note shortcut is now Option+Space"),
        ("Windows：支持粘贴截图和图片文件、导出 PDF 和打印，修复按词删除", "Windows: paste screenshots and image files, export PDF and print, and delete words correctly"),
    ]),
    ("0.1.5", &[
        ("应用更名为 Quiet.md", "The app is now called Quiet.md"),
        ("首页新增批量管理：创建副本、移动、删除", "Manage several documents at once from Home: duplicate, move, delete"),
        ("回收站可以一键清空", "Empty the Trash in one step"),
        ("插入菜单的图标可以用方向键移动", "Arrow keys move through the insert menu's icons"),
        ("删除全部文档后不再自动新建空文档", "Deleting every document no longer creates an empty one"),
        ("Windows：快捷键显示为 Ctrl / Alt，启动失败时会提示并记录日志", "Windows: shortcuts read Ctrl / Alt, and a failed launch explains itself and leaves a log"),
    ]),
];

static PENDING: AtomicBool = AtomicBool::new(false);
/// The library just moved to real folders: (documents, folders), until the card is closed.
static MIGRATED: std::sync::Mutex<Option<(usize, usize)>> = std::sync::Mutex::new(None);

/// The library was moved to real folders this launch: say so on the card.
pub fn migrated(r: &crate::store::MigrationReport) { *MIGRATED.lock().unwrap() = Some((r.docs, r.folders)); }

fn notes() -> Option<&'static [(&'static str, &'static str)]> { NOTES.iter().find(|(v, _)| *v == VERSION).map(|(_, n)| *n) }

/// At launch, once preferences and themes are loaded: a library that existed
/// before this launch and was last opened by an older version gets the card.
/// Records this version either way, so it shows only once.
pub fn startup(existed: bool) {
    let mut p = crate::settings::prefs();
    if p.seen_version == VERSION { return }
    let upgraded = existed && (p.seen_version.is_empty() || crate::update::newer(VERSION, &p.seen_version));
    PENDING.store(upgraded && notes().is_some(), Ordering::Relaxed);
    p.seen_version = VERSION.into();
    if let Err(e) = crate::settings::save(&p) { log::warn!("changelog: {e:#}"); }
}

/// The card, while it has not been closed: this version's notes, and the
/// move to real folders when it happened this launch.
pub fn card(on_close: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Option<AnyElement> {
    // the site's live demo is not an update anyone installed
    if cfg!(target_family = "wasm") { return None }
    let notes = notes().filter(|_| PENDING.load(Ordering::Relaxed));
    let moved = *MIGRATED.lock().unwrap();
    if notes.is_none() && moved.is_none() { return None }
    let title: String = if notes.is_some() { crate::localized_format!("已更新到 {}", "Updated to {}", VERSION) } else { crate::settings::tr("文档库已改为真实文件夹", "Your library now uses real folders").into() };
    // the notes are the card's body: in the dark `muted-foreground` (#a3a3a3, about 6:1 on the card)
    // rather than the caption grey, which sank to 3.7:1 there
    let body = if crate::theme::dark() { crate::design::color::muted_foreground() } else { Theme::text_caption() };
    let line = |text: String| div().w_full().min_w_0().flex().gap(px(6.)).text_size(px(12.)).line_height(px(18.)).text_color(body)
        .child(div().flex_none().child("·")).child(div().flex_1().min_w_0().child(text));
    // Padding, not margin: the scroll area's extent leaves a child's margin
    // out, so scrolled to the end the last line lost its bottom 6pt.
    let mut list = div().pt(px(6.)).w_full().min_w_0().flex().flex_col().gap(px(4.));
    if let Some((docs, folders)) = moved {
        let s = |n: usize| if n == 1 { "" } else { "s" };
        let lang = crate::settings::lang();
        let text = if cfg!(target_os = "macos") {
            crate::settings::localized(lang, "文档库改为真实文件夹：访达里看到的就是侧栏，文件以标题命名（{docs} 篇文档、{folders} 个文件夹）",
                || format!("文档库改为真实文件夹：访达里看到的就是侧栏，文件以标题命名（{docs} 篇文档、{folders} 个文件夹）"),
                || format!("The library now uses real folders: Finder shows what the sidebar shows, files named by title ({docs} document{}, {folders} folder{})", s(docs), s(folders)))
        } else if cfg!(target_os = "windows") {
            crate::settings::localized(lang, "文档库改为真实文件夹：文件资源管理器里看到的就是侧栏，文件以标题命名（{docs} 篇文档、{folders} 个文件夹）",
                || format!("文档库改为真实文件夹：文件资源管理器里看到的就是侧栏，文件以标题命名（{docs} 篇文档、{folders} 个文件夹）"),
                || format!("The library now uses real folders: File Explorer shows what the sidebar shows, files named by title ({docs} document{}, {folders} folder{})", s(docs), s(folders)))
        } else {
            crate::settings::localized(lang, "文档库改为真实文件夹：文件管理器里看到的就是侧栏，文件以标题命名（{docs} 篇文档、{folders} 个文件夹）",
                || format!("文档库改为真实文件夹：文件管理器里看到的就是侧栏，文件以标题命名（{docs} 篇文档、{folders} 个文件夹）"),
                || format!("The library now uses real folders: your file manager shows what the sidebar shows, files named by title ({docs} document{}, {folders} folder{})", s(docs), s(folders)))
        };
        list = list.child(line(text));
    }
    for &(zh, en) in notes.unwrap_or_default() {
        if moved.is_some() && zh == REAL_FOLDERS { continue }
        list = list.child(line(crate::settings::tr(zh, en).into()));
    }
    // The list's scroll position, kept between frames: the fade below shows while more is under it.
    thread_local! { static SCROLL: ScrollHandle = ScrollHandle::new(); }
    let scroll = SCROLL.with(|h| h.clone());
    let more = scroll.max_offset().y > px(0.5) && scroll.offset().y > -scroll.max_offset().y + px(0.5);
    let face = crate::design::color::card();
    // A card; at most half the sidebar, a longer list scrolls inside it.
    Some(Card::new("changelog").flex_none().max_h(relative(0.5)).min_w_0().overflow_hidden().mx(px(crate::sidebar::SB_X - 4.)).mb(px(2.)).pl(px(12.)).pr(px(6.)).pt(px(8.)).pb(px(10.))
        .child(div().flex_none().w_full().min_w_0().flex().items_center().justify_between()
            .child(div().text_size(px(13.)).line_height(px(20.)).font_weight(FontWeight::SEMIBOLD).child(title))
            .child(Button::ghost("changelog-close").icon("x").sized(ButtonSize::Xs)
                .on_click(move |e, w, cx| { PENDING.store(false, Ordering::Relaxed); *MIGRATED.lock().unwrap() = None; on_close(e, w, cx); })))
        .child(div().relative().flex_1().min_h_0().flex().flex_col()
            .child(crate::design::scroll::make_room(div().id("changelog-list").flex_1().min_h_0().overflow_y_scroll().track_scroll(&scroll), "changelog-list", 0.).child(list).child(crate::design::scroll::bar("changelog-list", &scroll, 0.)))
            // A line cut by the card's bottom edge fades out instead; gone once the list is at its end.
            .when(more, |d| d.child(div().absolute().left_0().right_0().bottom_0().h(px(24.))
                .bg(linear_gradient(180., linear_color_stop(face.opacity(0.), 0.), linear_color_stop(face, 1.))))))
        .into_any_element())
}
