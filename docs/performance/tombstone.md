# What a second window costs (the tombstone question)

Should a window in the background give up its editor and caches (a "tombstone", as browsers do with tabs)? This measures what a second window holds, by what it shows. Measured 2026-12-06, devtools release build of main (`b2bb52e4`), [tools/perf/mem/tomb.txt](../../tools/perf/mem/tomb.txt) with `tools/perf/mem_probe.py`.

Each run:
1. one window on a 3,000-word note;
2. a second window ("Open in new window") on something else;
3. 60 s idle with both;
4. the second window minimised;
5. the second window closed.

Two runs each, temporary libraries.
- `tomb-a`: the note, a second note, a board and the 100 MB `Big.md` side by side.
- `tomb-b`: the note and a folder of the 15,000 notes of `gen_library.py --vault 15000`.

Raw rows, with CPU time at each shot: [data/2026-12-06/tomb.jsonl](data/2026-12-06/tomb.jsonl).

The screen was locked during these runs, and every window counts as covered then. So "minimised" could not differ from "behind other windows". The 2 s look a shown window makes for folder changes was not exercised either: it runs every 30 s for a window that is not seen. [idle-497.md](idle-497.md) measured what macOS takes back from a hidden window with the screen awake: 151.8 MiB visible against 75.9 MiB hidden.

## Memory

Footprint in MB, the same state with one window and with two (the median of the two runs when they agree, both when they do not):

| Second window on | Added by the second window | Of which surfaces + GPU | Of which malloc (small + large) | Left after closing it |
|---|---:|---:|---:|---:|
| A note | +57 | +50 | +3 | +3 |
| A board | +58 | +50 | +3 | +1 |
| The folder of 15,000 notes | +123 | +50 | +67 | +46 |
| The 100 MB Markdown file | +632 | +50 | +579 | +350 and +1,015 |

- **A window costs about 50 MB of its own**: two drawables (IOSurface, 47 MB at 1280 × 800 pt on a 2× display) and a few MB of GPU buffers. The editor of an ordinary note or a board adds 3 MB. Closing the window gives all of it back.
- **The folder page of 15,000 notes** adds 67 MB of malloc: the window's own entry lists (sidebar rows, the folder's entries, the window's `entries`; docs/MEMORY.md, 大库内存). 46 MB of it stays after the window closes: freed, but not given back to the system.
- **The 100 MB file** adds 579 MB in the second window: the document model and its layout. In one run another 514 MB of malloc came in the 60 s after it opened, at no input. Closing the window gave back 280 MB, the window's surfaces and the large blocks. 350 MB stayed in one run and 1,015 MB in the other: malloc's small regions, freed and not returned.
- With the first window alone, malloc's small regions also fell from 285 to 137 MB within the first 60 s in most runs. The library with `Big.md` beside the notes is read for search, and malloc returns that memory lazily.

## CPU

Idle CPU over 60 s, from the process's CPU time:

| | One window | Two windows |
|---|---:|---:|
| Note | 0.67, 0.70% | 0.67, 0.62% |
| Board | 0.78, 0.68% | 0.85, 0.73% |
| Folder of 15,000 | 0.77, 0.80% | 0.63, 0.80% |
| 100 MB file | 0.57, 0.75% | 0.88, 0.72% |

The second window adds no CPU that can be told from the noise. The per-window loops (folder shape every 2 s while seen, else every 30 s; reminders) cost nothing visible here, with every window covered.

## What follows

- **No tombstone for ordinary windows.** What a background window holds is its drawables, which macOS already shrinks for a hidden window, and a few MB of editor. Releasing the editor would save about 3 MB a window.
- **The big document is the case that matters.** It does not call for tombstones either, because closing the window still leaves 350 MB to 1 GB behind. The model's size is what to fix: 9.9× the file, see the 12-05 notes. So is memory that stays after a document is gone, for which malloc's pressure relief after a big document closes is the cheap first step. And the growth after opening, at no input, wants explaining before anything else.
- **Shared entry lists for windows on a big folder** (an `Arc` copied on write): measured 67 MB a window at 15,000 notes, more than the 25 MB estimated. It stays on the list.
- **App-wide polling instead of per window**: no measurable CPU at idle. It is cleanup for clarity, not for speed. Recheck with the screen awake, where a seen window looks every 2 s.
