# Memory fixes, 2026-12-06: big documents and the 瀑布流

Measured on the M5 Pro with devtools release builds of main, temporary libraries, the screen locked. Frames were rendered offscreen by the harness and never presented, so frame times are CPU times per frame. Raw data is in [data/2026-12-06/](data/2026-12-06/).

## Big documents (0e96cb1d)

The 100 MB `Big.md` of [tombstone.md](tombstone.md), opened with nothing else done.

**A minute after opening, the footprint went from 1055 to 1585 MB.** The live heap did not change: 1959 MB before, 1960 MB after, by MallocStackLogging. Two loops walked the whole document every minute for its 日期提醒, the workspace's (`check_reminders`) and the editor's (`RmUi`):
- each walk took 100–200 ms of main thread;
- each walk touched every block, paging back in the model that macOS had compressed while it sat unread.

`Core::reminders` now keeps the list until the document changes (`generation`). Two runs after the fix: 1057 and 1054 MB at 89 s, flat from 9 s on.

**After its window closed, a 100 MB file kept 100 MB.** This was its text as last read, kept to tell this app's own writes from another program's. Leaving the page forgets it; closing the window did not. It now does. Measured 50 s after closing the second window:

| | Before | After |
|---|---:|---:|
| Footprint | 392 MB | 294 MB |
| Live heap | 705 MB | 591 MB |

Not a leak. [tombstone.md](tombstone.md) measured 350 MB to 1 GB left behind 10 s after closing, but that was memory freed and not yet returned. After 50 s the document's model and layout are gone.

What 1.96 GB of live heap holds with the 100 MB file open, by allocation stack:

| | MB |
|---|---:|
| The document model (`load_then_open`) | 998 |
| The editor's per-block overlay data (`render_overlays`, 740,000 blocks) | 113 |
| GPUI's list state for every item (`list::splice`) | 72 |
| The file's text, as read (two copies) | 100 + 98 |
| Fonts, menus, Metal and the rest of a window, the same for any page | about 340 |

The model is still 9.9× the file's size. That is the next step for big documents, together with the overlay data built for every block rather than for those in view.

## 瀑布流 (masonry): textures kept for every picture seen

[tools/perf/masonry.txt](../../tools/perf/masonry.txt) on the 3,000 pictures of `gen_library.py --gallery 3000`: open the folder, scroll slowly, fast, deeper, back up, then 35 s idle. Footprint in MB at each shot:

| | top | slow | fast | deeper | back | idle |
|---|---:|---:|---:|---:|---:|---:|
| Before (2 runs) | 201–206 | 378–390 | 1054–1072 | 1522–1566 | 2220–2358 | 2151–2296 |
| After (3 runs) | 206–207 | 365–372 | 476–666 | 416–527 | 532–738 | 385–418 |
| GPU part, before | 101–105 | 225–234 | 847–867 | 1253–1290 | 1990–2117 | 1990–2125 |
| GPU part, after | 105 | 214–219 | 270–367 | 199–262 | 312–427 | 209–253 |

The decode cache was bounded. It held about 70 pictures, evicted the rest and dropped their atlas tiles. The textures still stayed.

The cause was the blurred stand-ins shown while a picture decodes (`image::tiny`, 24 px). Each picture had one, uploaded to the same atlas textures as the big pictures, and they were never removed while the stand-in was kept: up to 4,000 of them. A 1024² texture holds one picture of a column and a scatter of these, and it is freed only when every tile in it is gone. So every texture a picture ever used stayed.

With the stand-ins off, the GPU part stayed between 30 and 276 MB. A stand-in not drawn for 2 s now leaves the atlases, and its pixels stay in the cache for the next time (`TINY_IN_ATLAS`).

Also: the cache's 64 MB cap counted a picture by the pixels it holds on the CPU, which is nothing once uploaded (`hollow`). It now counts a picture by its size in the atlas.

**CPU.** The whole scroll used 19.4–20.8 s of CPU before and 14.4–16.2 s after. Frame CPU time in the long scroll back up, p50 / p95:

| | p50 | p95 |
|---|---:|---:|
| Before | 2.45–2.59 ms | 3.19–3.39 ms |
| After | 1.89–2.37 ms | 2.61–3.18 ms |

No frame was dropped in either. In the 35 s idle tail the app used 0.3 s of CPU (0.9%), or 6.7 s in one run before the fix. The 2 s look at the folder is in that 0.9%.

### The other suspects, by what this measured

| Suspect | What was measured |
|---|---|
| Decode cache not bounded by the view | It was bounded. The textures were not freed, as above. Fixed. |
| Hover zoom decodes 1.5× and the viewer's size | Not exercised by the script. To measure with a hover script. |
| Slider or resize across a step decodes the batch again | Not exercised. To measure. |
| `pictures()`: a stat every 2 s, a rescan every 15 s | Within the 0.9% idle CPU of a folder of 3,000 pictures. Low. |
| A blur stand-in and mean colour per picture | No frame dropped coming in, and the first screen at 206 MB. Its memory cost was the atlas pinning, fixed. |
| Layout recomputed O(n), a spring per card | Frames 1.6–2.4 ms p50 while scrolling 3,000 cards. Low. |
| `pictures_used_under` on every scan | Inside the same idle 0.9%. Low. |

## Two windows: one list of pages for all of them

Every window held its own list of every page, copied from `SharedStore`, which held one more. [tombstone.md](tombstone.md) put a second window on the folder of 15,000 notes at 67 MB of malloc. With malloc stack logging the window's lists came to about 26 MB of it:
- the library listed again when the window opened: 14 MB of new rows;
- the folder page's cards for the 15,000 notes (`level_of`): 12 MB.

The rest is the window itself, as for any page.

Now:
- `SharedStore` makes the window's rows once, sorted as the windows sort them, and every window holds that list (`Rows`, an `Arc`).
- A window that changes its rows copies them first (`Entries::edit`); it can't reach the shared list to change it. A test covers this.
- A change the library itself makes to a row, the visit time that opening a page or folder writes (`touch`), is made once and handed to every window holding the same list (`edit_rows_everywhere`). Before, it copied the whole list in the window that opened the page.
- A new window still lists the library, and the windows already open take that list.
- Windows on the same folder share its cards (`shared_level`).

[tools/perf/mem/two-windows.txt](../../tools/perf/mem/two-windows.txt), three runs each, live heap by malloc stack logging:

| | Before | After |
|---|---:|---:|
| Heap the second window adds | 95.5–96.6 MB | 81.8–83.8 MB |
| Heap with both windows | 805.7–805.8 MB | 793.4–793.9 MB |
| Footprint with both windows | 417–424 MB (one run 271) | 386–404 MB |

The footprint moves with what macOS compresses, so the heap is the measure here. Raw rows and the heap of the second window by allocating code: [data/2026-12-06/two-windows.txt](data/2026-12-06/two-windows.txt).

What a second window adds now is its drawables and its views, the same as for any page, plus the cards of the folder it shows when no other window shows that folder.

**Still to do.** Opening a page still copies the list once (7–11 MB for 15,000 pages, freed when every window has moved over) to change one row's visit time. Fields that change often, such as the visit time, could move out of `Entry` into a small table of their own; then opening a page copies nothing.

## One look at the disk, and reminders, for all windows

Each window ran its own loops: a look at the disk (its own watch, the folders' shapes, a listing of what changed) and the 日期提醒. With two windows, a reminder came up twice (f12534ba fixed that: one loop asks every window what fell due and posts each reminder once, tested in `reminders.rs`).

The disk is now looked at once for the app (`disk_poll`):
- one watch over what all the windows show (every top-level folder, and each window's open document's folder when it is outside them). A window that closes takes what only it showed off the watch; the look stops with the last window;
- every couple of seconds while some window can be seen and the system can't report changes, else every half minute, and at once when a window is seen again;
- each folder's shape is compared once, and what changed is listed once, for every window to take (`entries::share_with_all`). A folder gone from the disk or back is told to every window, not only to the first that asked;
- each window's open document is still looked at for that window.

What changed goes to `disk_poll::on_external_change(cx, &Changes)`, once for the app after the windows took it in:
- the top-level folders listed again, each with `wrote_here`, whether this app wrote there since the last look;
- the paths the system reported (macOS; None where it doesn't say which);
- the open documents read again.

It is empty for now; the 用 Git 记录？ prompt is to go there.

[tools/perf/mem/poll.txt](../../tools/perf/mem/poll.txt), two runs each. CPU over 30 s idle:

| | One window | Three windows | Three minimised |
|---|---:|---:|---:|
| Before (a loop a window) | 0.60, 0.70% | 0.67, 0.87% | 0.77, 0.77% |
| After (one loop) | 0.83, 0.57% | 0.83, 0.63% | 0.83, 0.80% |

Three windows cost what one does, within the runs' spread, before and after. The screen was locked, so every window counted as unseen: the 30 s fallback, with FSEvents reporting changes. The case the change matters for, three windows seen on a disk the system can't watch (Linux, a network drive), each looking every 2 s before, wants a recheck with the screen awake.

A file written into the library from outside showed up in all three windows' sidebars within the 6 s the script waits. A document open in all three and appended to from outside was read again in each. Raw rows: [data/2026-12-06/poll.jsonl](data/2026-12-06/poll.jsonl).
