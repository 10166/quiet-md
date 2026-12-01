<h1 align="center">Quiet</h1>

<p align="center">
  <b>Fast, quiet notes that live on your computer.</b><br>
  A native notes app built with Rust + GPUI: real folders, Markdown that formats itself, and a whiteboard inside your notes. Free and open source.
</p>

<p align="center">
  English · <a href="README.zh-CN.md">简体中文</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a>
</p>

<p align="center">
  <a href="https://github.com/10166/quiet-md/releases/latest"><img src="https://img.shields.io/github/v/release/10166/quiet-md?label=release&color=2f6feb" alt="Latest release"></a>
  <a href="https://github.com/10166/quiet-md/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/10166/quiet-md/ci.yml?label=CI" alt="CI status"></a>
  <img src="https://img.shields.io/badge/platform-macOS%20%7C%20Windows%20%7C%20Linux-lightgrey" alt="macOS, Windows and Linux">
  <img src="https://img.shields.io/badge/built%20with-Rust%20%2B%20GPUI-dea584?logo=rust" alt="Built with Rust and GPUI">
  <a href="LICENSE"><img src="https://img.shields.io/github/license/10166/quiet-md?color=green" alt="MIT license"></a>
  <img src="https://img.shields.io/badge/status-beta-orange" alt="Beta">
</p>

<p align="center">
  <a href="https://github.com/10166/quiet-md/releases/latest"><img src="docs/images/download-macos.svg" height="56" alt="Download for macOS"></a>
  &nbsp;
  <a href="https://github.com/10166/quiet-md/releases/latest"><img src="docs/images/download-windows.svg" height="56" alt="Download for Windows"></a>
  &nbsp;
  <a href="https://github.com/10166/quiet-md/releases/latest"><img src="docs/images/download-linux.svg" height="56" alt="Download for Linux"></a>
</p>

<p align="center">
  <a href="https://quiet.md/?lang=en"><b>Website</b></a> ·
  <a href="#download"><b>Download</b></a> ·
  <a href="#features">Features</a> ·
  <a href="#performance">Performance</a> ·
  <a href="CONTRIBUTING.md">Contributing</a>
</p>

<p align="center">
  <img src="docs/images/readme-home.webp" width="100%" alt="Quiet on a pixel-art meadow: the sidebar lists folders, and the top-level folder's page shows each folder as a stack of note cards with pictures.">
</p>

> [!NOTE]
> Quiet is in **beta** and changing quickly. If you hit a bug or have an idea, please [open an issue](https://github.com/10166/quiet-md/issues) — or better, send a pull request.

## Why Quiet

**📁 Your notes are just files.** No account, no cloud, and nothing goes over the network by default, apart from the optional update check, anonymous daily usage counts from the app and the `quiet` command line tool (only counts such as how often the app was opened; turn them off in Settings › General › Anonymous usage statistics), and font downloads you cause: the handwriting font for Chinese, Japanese and Korean the first time a whiteboard needs it, and a downloadable document font when you pick one. Every folder in the sidebar is a real folder on your disk, and every note is a file named after its title: `.md` for Markdown, `.xml` for rich documents. Sync them with iCloud, Git or anything you like. If you ever stop using Quiet, your files stay right where they are.

**⚡ Native, and fast.** The whole interface is drawn on the GPU by Rust and [GPUI](https://www.gpui.rs/). No Electron, no WebView. In a one-million-character note, typing takes about 5 ms a frame, and a 120 Hz display allows 8.3.

**✍️ Write and draw in one place.** Type `#`, `-`, `[]` or `>` and Markdown formats itself. When words are not enough, put a whiteboard right in the note. Rich notes are stored in the Feishu (Lark) DocxXML format, so pasting from Feishu or a web page keeps its structure.

## Features

### Write

<p align="center">
  <img src="docs/images/readme-write.webp" width="100%" alt="A long note open in Quiet, with headings, inline math and a table of ion concentrations.">
</p>

Headings, lists, to-dos, quotes, callouts, columns, tables with merged cells, code with syntax highlighting, LaTeX math, images, files and covers. Markdown shortcuts work as you type, and the `/` menu has everything else. Mention another note to link it; the other note lists its backlinks. Databases keep records with select, date, number, formula, lookup and link fields, in views you filter, sort and group; each cell of a Notes column is a real note. The … menu has Focus Mode, Typewriter Mode and Paragraph Focus, and View › Zoom In enlarges the text alone.

### Draw

<p align="center">
  <img src="docs/images/readme-board.webp" width="100%" alt="A board in Quiet: pictures and maps laid out with handwritten labels, boxes and connecting arrows.">
</p>

Boards are a whiteboard ported from Excalidraw: shapes, arrows that stay attached, freehand, text, sticky notes, frames and pictures. Put one inside a note, or keep it as an `.excalidraw` file that excalidraw.com opens. Zoom with a trackpad pinch; a board with 10,000 shapes stays smooth.

### Organize in real folders

The sidebar groups your top-level folders. Open one and its page shows subfolders as stacks of their pages, and the list view sorts by any column. Add any folder on your computer with **Add Folder** and it is used where it is. Hold a note over a folder and it opens for you; folders go inside folders, pages and folders move between top-level folders, and every move can be undone. Pin notes to the top of the sidebar, search every title and line from the search icon or `⌘ J`, and find and replace within a note, with regular expressions if you like. Deleted notes wait in the Trash for as many days as you choose. A Markdown file opened on its own is edited in its own window, right where it is.

### Bring your notes

Import from Another App… (in the File menu) finds your Obsidian, Logseq, iA Writer and Typora libraries and SiYuan workspaces on this computer and copies them in, leaving the originals alone. Obsidian `[[wikilinks]]` keep working: click one to open the note it points to. Later, drag Markdown files and folders onto a folder's page or straight into a sidebar folder. Notes go out again as Markdown or PDF, or straight to the printer.

### Work with agents

The `quiet` command line tool lets an AI agent (Claude Code, Codex and others) read, search and edit the same library you write in. It finds blocks by outline, edits through the same engine as the app, rewrites links when notes move, adds rows to databases and draws on boards, and refuses to overwrite what you changed since it read. A note you have open takes in the agent's edit as it lands, every save keeps the previous text as a version, and `quiet run` takes a whole JavaScript script as one change that is written in full or not at all. Settings › Agent gives your agent one line to paste and, on macOS, installs the command. The [Quiet agent skill](#use-with-ai-agents) teaches Claude Code, Codex and other agents to reach for `quiet` whenever you ask about your notes. `quiet` counts which of its commands run each day, under a random id and never with your notes, and sends the counts once a day; `quiet telemetry off`, `DO_NOT_TRACK=1` or turning off Settings › General › Anonymous usage statistics stops it.

`quiet` ships inside the app. On macOS, put it on your PATH with `ln -s /Applications/Quiet.app/Contents/MacOS/quiet /usr/local/bin/quiet`; on Windows it sits beside `quiet_md.exe` in the install folder. See [docs/design/CLI.md](docs/design/CLI.md).

### And more

- **Version history**: every note keeps snapshots as it saves (20 by default, up to 30). Open one to see what changed in place, restore it in one click, or give it a name.
- **Quick notes**: on macOS, a global shortcut (`⌥ Space` by default) opens a small note window over any app.
- **Your look**: four built-in styles — Craft, Feishu, Notion and Obsidian — each with a dark look worked out from its colours, or your own CSS ([docs/THEMES.md](docs/THEMES.md)). Choose the interface and document fonts.
- **Your keys**: press `⌘ /` to see every shortcut, and rebind or clear any of them. On Windows and Linux, Ctrl stands in for ⌘ and Alt for ⌥.
- **Your language**: English, Simplified Chinese, Traditional Chinese, Japanese, Korean, Spanish, French, Arabic and Turkish. Arabic text joins its letters and runs right to left.
- **Housekeeping**: Settings › Documents finds images and files no note uses any more and moves them out once you confirm.
- **Updates**: new versions install from inside the app after their signature is verified. Automatic checks can be turned off.

## Roadmap

- [x] Rich documents: headings, lists, callouts, tables, columns, code, math, images and files
- [x] Markdown files, opened and edited in place
- [x] Boards: hand-drawn diagrams and sketches, inside notes or on their own
- [x] Open any folder in place, side by side in the sidebar
- [x] Import from Obsidian, Logseq, SiYuan, Typora, iA Writer and any Markdown folder
- [x] Writing modes: focus, typewriter and paragraph focus
- [x] Themes, dark mode and nine languages
- [x] A `quiet` CLI and skill for AI agents
- [ ] Databases (in progress)
- [ ] Mermaid diagrams (in progress)
- [ ] Mobile support: iPhone, iPad and Android (in progress)
- [ ] Sync across devices (in progress)
- [ ] Document properties
- [ ] Web clipper

## Download

<p align="center">
  <a href="https://github.com/10166/quiet-md/releases/latest"><img src="docs/images/download-macos.svg" height="56" alt="Download for macOS"></a>
  &nbsp;
  <a href="https://github.com/10166/quiet-md/releases/latest"><img src="docs/images/download-windows.svg" height="56" alt="Download for Windows"></a>
  &nbsp;
  <a href="https://github.com/10166/quiet-md/releases/latest"><img src="docs/images/download-linux.svg" height="56" alt="Download for Linux"></a>
</p>

| Platform | Package | Requirements |
|---|---|---|
| **macOS** (Apple Silicon) | [quiet-md-macos-arm64.dmg](https://github.com/10166/quiet-md/releases/latest) | macOS 13 or later |
| **Windows** (x64) | [quiet-md-windows-x64-setup.exe](https://github.com/10166/quiet-md/releases/latest) | Windows 10 version 1809 or later |
| **Linux** (x86_64, experimental) | [quiet-md-x86_64.AppImage](https://github.com/10166/quiet-md/releases/latest) | glibc 2.35 or later (Ubuntu 22.04 and newer) |
| **macOS** (Intel) | [quiet-md-macos-x86_64.dmg](https://github.com/10166/quiet-md/releases/latest) | macOS 13 or later |

- **macOS**: open the `.dmg` and drag Quiet onto the Applications shortcut beside it, then open it from Applications. The app and the disk image are signed and notarized by Apple. The `.zip` on the Releases page holds the same app; it is what in-app updates download.
- **Windows**: run the installer. By default it installs for the current user only, and uninstalling never deletes your notes. If SmartScreen appears on first launch, click **More info → Run anyway**.
- **Linux** (experimental): `chmod +x quiet-md-*.AppImage` and run it; without FUSE, add `--appimage-extract-and-run`. AppImage 0.1.10 and later support in-app updates; older Linux versions need a one-time manual install. Interactive testing so far covers Omarchy on Wayland; see the [Linux notes](CONTRIBUTING.md#linux-experimental).

You can also download from [quiet.md](https://quiet.md/?lang=en). Every release and its SHA-256 checksums are on [GitHub Releases](https://github.com/10166/quiet-md/releases).

On first launch, Quiet opens straight into a **Quiet Notes** folder in your Documents (or the `Quiet.md` folder an earlier version made there) with a **Getting started** guide — a ten-minute tour of the main features. Existing notes are never overwritten. Add other folders or bring notes from other apps whenever you like, from the File menu.

## Use with AI agents

> **Requires Quiet 0.2.0 or later.** The Agent settings page and the `quiet` commands the skill relies on arrive in 0.2.0; earlier versions may not have `quiet` at all. If `quiet` isn't found, a command is unknown, or Settings has no Agent, update to the latest Quiet from [quiet.md](https://quiet.md).

Two pieces: the `quiet` command line tool, which ships inside the Quiet app, and the agent skill in [`skills/quiet-md`](skills/quiet-md/SKILL.md), which teaches the agent to use it.

1. **Install the skill** with the [skills](https://github.com/vercel-labs/skills) CLI (needs Node.js):

   ```sh
   npx skills add 10166/quiet-md -g -y -a claude-code   # or -a codex, …; leave out -a to choose
   ```

2. **Put `quiet` on your PATH.** macOS: Settings › Agent › Install Command (设置 › Agent › 安装命令行工具; called Agent Connector in 0.2.0) in Quiet (it links `quiet` into `~/.local/bin`), or `ln -sf /Applications/Quiet.app/Contents/MacOS/quiet ~/.local/bin/quiet`; the Homebrew cask links it for you. Windows: the installer adds it to your PATH (open a new terminal). Linux: `bin/quiet` in the `.tar.gz`, or a link named `quiet` to the AppImage.

3. **Check:** `quiet ls` lists the folders Quiet has open.

An agent can do all of this for you. Tell it: *Install the Quiet skill and CLI by following https://github.com/10166/quiet-md/blob/main/docs/AGENT_INSTALL.md*. That page gives each agent (Claude Code, Codex, others) the exact commands.

## Performance

Frame processing time over 100 consecutive operations in a mixed document of **1 million characters** and 549 chapters:

| Operation | P50 | P95 |
|---|---:|---:|
| ⌨️ Typing | **5.06 ms** | 5.78 ms |
| ⌫ Backspace | **4.99 ms** | 5.55 ms |
| 🖱️ Scrolling | **2.08 ms** | 4.14 ms |

A 120 Hz display gives each frame 8.3 ms. Even at P95 on a million-character document, there is headroom left.

| | |
|---|---|
| macOS download | ~18 MB |
| Windows installer | ~14 MB |
| Runtime | No WebView, no Electron, no background services |

<sub>Apple M5 Pro / 48 GiB, macOS 26.5, release build. Methodology and scripts to reproduce: [docs/PERFORMANCE.md](docs/PERFORMANCE.md).</sub>

## Contributors

Thanks to everyone who has helped build Quiet. Issues and pull requests are welcome: building, testing and code conventions are in [CONTRIBUTING.md](CONTRIBUTING.md).

[![Contributors](https://raw.githubusercontent.com/10166/quiet-md/contributors-assets/docs/images/contributors.svg?v=1)](https://github.com/10166/quiet-md/graphs/contributors)

## Community

WeChat users can scan the code below to join our user group. A Discord server is coming soon.

<img src="docs/images/wechat-group.webp" alt="WeChat user group" width="200">

## Recent updates

- **0.2.1** (Dec 1): the app is now called Quiet, large libraries use far less memory and feel smoother, and many fixes for what people reported after 0.2.0.
  - **Now called Quiet**: Quiet.app on macOS; quiet.md is the website. The in-app update replaces the old quiet.md.app with Quiet.app and moves the old copy to the Trash; on Windows the shortcuts are renamed and the install folder stays. Libraries, settings and the `quiet` command line are unchanged.
  - **Lighter and smoother**: a 15,000-note library in two windows takes about 330 MB instead of about 935 MB. The CPU is no longer kept busy when idle, a folder page draws only the rows in view, and hovering folder cards, opening pages, switching windows and opening large databases are all faster.
  - **Editing**: drag from the page's left or right margin to select several blocks; hold ⌘ and scroll, or pinch on the trackpad, to zoom the note's text (Ctrl+wheel on Windows and Linux); the `/` menu filters while an input method is still composing and reads labels in pinyin, so `/biao` finds 表格 (Table).
  - **Copy and paste**: copies carry formatting on all three platforms, for Feishu, Word and browsers; a picture copied on its own pastes straight into chat inputs such as Doubao, WorkBuddy, WeChat and Feishu.
  - **Markdown**: footnotes and callouts such as `> [!tip]` show and are saved as they were; Obsidian pictures with `|width` show; column widths set in a Markdown table survive reopening; Obsidian-style files no longer gain blank lines.
  - **Folders and sidebar**: Pinned items and top-level folders can be reordered by dragging; titles sort the way the Finder lists names ("Chapter 2" before "Chapter 10"); opening an item no longer reorders the list; folders made or emptied in the Finder show up; folders have Open in New Window.
  - **Security**: links open only in a browser, mail or VS Code; table attachments open only when they are files of the library, and runnable ones (apps, scripts, installers) are shown in the file manager instead.
  - **Also fixed**: a version is saved before another program rewrites a document (#488); emptying text while an input method is composing no longer crashes (#505); a table nobody resized fills the text column (#485).
- **0.2.0** (Nov 28): folders became the top level, with no separate Home; one design system after shadcn/ui; databases for everyone; Focus, Typewriter and Paragraph Focus writing modes; the `quiet` command line for AI agents; clearer dark mode; libraries upgrade to FORMAT 6.
- **0.1.18** (Nov 24): several folders open side by side in the sidebar, each a section of its own with its own Trash, version history and document theme, to rename or remove. A note can have child pages, which move and are renamed with it. Right-click menus for text, the caret and table cells. Mermaid code blocks show their diagram (macOS and Windows), with a switch back to the code. Relative links to files open, and follow files that move. Selected text turns into an inline equation. Full-width Markdown markers typed with a Chinese input method work, and an optional setting adds spaces between Chinese and English. A search result found in the body opens the note at the match. Text size for the note, heading, bold and italic colors in themes, indent guides in the folder tree, and a Traditional Chinese interface. Find and replace with regular expressions. Obsidian `[[wikilinks]]` open the note they point to. A Turkish interface, and Arabic laid out right to left. Choose the interface and document fonts, and clear out images and files no note uses. Search keeps up with large libraries, and deleting many notes is quicker. A setting for whether Backspace returns to the title; on Windows and Linux, Copy as Markdown is now Ctrl+Shift+M. Data tables get version history and can be made from CSV files; typing on a selected cell replaces it, and on Windows a cell opened by a click now takes typed keys. Preferences and shortcuts are now kept on each computer and no longer sync between devices; custom themes still do. Fixed a crash when a space typed after a multi-byte whitespace character triggered an autolink.
- **0.1.17** (Nov 20): comments and the other multiline inputs. Long comments, replies and formula editors scroll inside their own bounds, keep the caret in view and clip cleanly instead of covering the buttons below; on wide screens, long reply lists scroll on their own.
- **0.1.16** (Nov 20): Settings › AI turns on an MCP server that listens on this computer only, so an AI agent can search your notes and edit them block by block. Every edit saves a version first, and ⌘Z undoes it. Cloud sync names each device after its computer by default.
- **0.1.15** (Nov 20): comments on selected text (⌘⌥M) or on a whole block, with replies and a resolved state: cards float beside their paragraphs on wide screens, and a drawer slides out on narrow ones. SVG images render as crisp vectors, local, remote and inline, in the lightbox, on Home cards and on boards; SVG code blocks preview live and switch to their source.
- **0.1.14** (Nov 20): data tables, standalone or embedded in a note, with formulas, filters, grouping, links and CSV import and export. Local folders open in place. Cloud sync with a self-hosted server, an offline queue, a block-level three-way merge and optional end-to-end encryption; idle sync intervals, storage usage and a redesigned admin portal. In-app updates now come from this project's own releases on GitHub (10166/quiet-md).
- **0.1.13** (Nov 17): boards — a whiteboard ported from Excalidraw, as a block in a note or a standalone `.excalidraw` file, fast with 10,000 shapes. Version history for every note (… › Version history). French and Arabic interfaces. Copy as Markdown, copy a file's path, and switch the library folder in Settings. Pasted web images are saved into the library. Less memory on picture-heavy pages and smoother sidebar scrolling.
- **0.1.12** (Nov 14): drag files from Finder, or a file from Files on this computer, straight into a sidebar folder or between rows; the whole page lights up as a drop target. Redesigned Home cards with squircle corners, an Open in Finder menu, breadcrumbs that start at My documents, a minimum window width that keeps room for the note, and a solid sidebar in full screen. Fixes a hang when creating a document in a folder.
- **0.1.11** (Nov 13): the library is now real folders, with files named by title; older libraries move over automatically, with a backup. A new first launch that sets the language, library location and quick-note shortcut and imports notes from Obsidian and other Markdown apps. Japanese, Spanish and Korean interfaces; display math in Markdown; documents reopen where you left off; faster launch and lower memory use.
- **0.1.10** (Nov 10): choose a document type from the New menu, scroll wide tables horizontally, preserve Markdown column alignment, and keep the caret visible in long fields.
- **0.1.9** (Nov 8): fix Cmd+Q on macOS, unresponsive window controls on Windows, and text selection hidden by highlight colors.
- **0.1.8** (Nov 9): edit local Markdown files in place, import folders while keeping `.md`, and organize notes in nested folders with drag and undo. Lower image and preview memory use; steadier table resizing and refined menus. First launch chooses a supported system language. Experimental Linux AppImage packaging.
- **0.1.7** (Nov 6): safer multi-window saving, conflict recovery and disk writes; restricted export file access; Markdown exports keep inline attachments. Fixed Chinese input deletion with Weasel on Windows.
- **0.1.6** (Nov 6): smoother window switching and typing, wider tables, regular saves during continuous typing, and Option+Space for global quick notes on macOS. Windows adds image paste, PDF export and printing, with corrected word deletion.
- **0.1.5** (Nov 5): the app is now called Quiet.md; your library and notes stay where they were.
  - Manage several documents at once from Home: duplicate, move or delete them together.
  - Empty the Trash in one step; arrow keys move through the insert menu's icons; deleting every document no longer creates an empty one.
  - After an in-app update, the sidebar shows once what changed in the new version.
  - Windows: shortcuts and the built-in guide read Ctrl / Alt, and a failed launch explains itself and leaves a log.
- **0.1.4** (Nov 5):
  - In-app updates: when a new version is out, an **Update** button appears at the top of the sidebar. The download is verified against its signature, and a restart finishes the install; open documents are saved first. Automatic checks can be turned off in **Settings › General**. A check only fetches a version manifest and sends no data. Version 0.1.3 and earlier need a one-time manual download of 0.1.4.
  - Dark mode: choose System, Light or Dark in **Settings › Appearance**. Built-in and custom themes all have a dark look; export and printing stay light.
- **0.1.3** (Nov 4): sidebar text is readable again when macOS is in dark mode.
- **0.1.2** (Nov 4): the standard macOS menus and shortcuts (Hide, Minimize, Zoom, Full Screen); clicking the Dock icon reopens a window after the last one was closed. Fixed some Chinese characters rendering with the wrong glyphs.
- **0.1.1** (Nov 3): first Windows x64 release, installed per user, keeping your notes on uninstall. Polished the Chinese and English interface and the built-in guide.

Full notes for each version are on [Releases](https://github.com/10166/quiet-md/releases).

## License

The code is licensed under [MIT](LICENSE). Third-party code, fonts and assets are listed in [THIRD_PARTY.md](THIRD_PARTY.md).

The following are not covered by the MIT license and should be replaced in forks:

- The Nucleo icons in `assets/icons/` (82) and `assets/editor-icons/` (24) are under a commercial Nucleo license. Do not extract or redistribute them on their own.
- The name "Quiet" and the app icon.

## Star History

<a href="https://www.star-history.com/#10166/quiet-md&type=date">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/svg?repos=10166/quiet-md&type=date&theme=dark" />
    <img alt="Star History Chart" src="https://api.star-history.com/svg?repos=10166/quiet-md&type=date" />
  </picture>
</a>
