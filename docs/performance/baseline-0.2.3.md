# Performance baseline: 0.2.3

The same harness and machine as [baseline-0.1.14-0.2.1.md](baseline-0.1.14-0.2.1.md), measured 2026-12-06 between 02:07 and 03:08 with the machine otherwise idle.

| Item | Value |
|---|---|
| v0.2.3 | The shipped arm64 binary (`quiet-md-0.2.3-macos-arm64.zip`, sha256 `752f2a982c01…`) |
| v0.2.1, v0.2.0 | Built from their tags with the shipped profile (`cargo build --profile dist --locked`) |
| Bundles | Copies of the shipped bundle with their own bundle ids and ad-hoc signatures (`mkbundle.sh`) |
| Runs | Builds alternate run by run. 5 runs for the 15,000-note launches and the 50 MB file, 4 for the rest. |
| Window | 1280 × 800 pt, parked past the outer screen edge with 24 pt showing, the app not activated |

Raw results: [data/2026-12-06/](data/2026-12-06/) (`mem15k` and `open50` for all three builds; `base` and `basemem` for 0.2.1 against 0.2.3; `normal-main` is a recheck, see below). Tables: `python3 tools/perf/launch/summarize.py <file>`.

## Launch and opening

Median (range) in ms from exec.

| Scenario | 0.2.1 window | 0.2.3 window | 0.2.1 content | 0.2.3 content |
|---|---:|---:|---:|---:|
| Guides | 300 (244–384) | 364 (264–473) | 359 | 418 |
| 1,000 notes | 475 (453–506) | 524 (466–558) | 523 | 572 |
| 10,000 notes, first launch | 525 | 514 | 2964 (2153–7395) | 2214 (1898–2556) |
| 10,000 notes | 608 | 590 | 721 | 706 |
| Flat folder of 10,000 | 626 | 623 | 679 | 691 |
| A note | 459 | 504 | 519 | — (see below) |
| 50 MB Markdown | 2122 (1453–2434) | 480 (357–622) | 2171 | 1767 |
| 100 MB Markdown | 4240 (4080–4278) | 547 (482–658) | 4291 | 3615 |

- The guides and 1,000 notes are 50–60 ms later on 0.2.3 here, but within the runs' spread. The memory runs, which also measure the window, put the two level: guides 369 against 382 ms, 1,000 notes 478 against 473 ms.
- **First launch of 10,000 notes** settles 750 ms sooner. The metadata is written by 1602 ms instead of 2344 ms, from the ordered flush of the metadata shards (d7f836a8).
- **Big Markdown files**: the window appears in about half a second whatever the size (af99ed22 reads and parses them off the main thread), and the content is there sooner too.

### The 50 MB file (the 1.1 s against 0.5 s report)

Opening a 50 MB Markdown file had gone from about 0.5 s of parsing in 0.2.0 to 1.1 s in 0.2.1. Bisected with the Markdown parser alone: 1853ff39 made the parse slower (0.2.0 580 ms, 0.2.1 797 ms). 9bff481a brought it back below 0.2.0 (main 519 ms), and af99ed22 moved it off the main thread.

All three builds, five runs each:

| | 0.2.0 | 0.2.1 | 0.2.3 |
|---|---:|---:|---:|
| Window (ms) | 1855 (1138–1951) | 2122 (1453–2434) | 480 (357–622) |
| Content (ms) | 1895 | 2171 | 1767 |
| CPU (s) | 2.2 | 2.5 | 1.7 |
| Footprint (MiB) | 882 | 881 | 766 |

## Typing and scrolling

| | 0.2.1 | 0.2.3 |
|---|---:|---:|
| Key to display p50 / p95 / max (ms) | 47.1 / 57.9 / 88.2 | 46.6 / 57.7 / 81.1 |
| Note scrolled: longest gap (ms) | 70.8 (50–550) | 58.3 (33–158) |
| List and sidebar scrolled: frames shown of 475 refreshes | 360 | 346 |
| List and sidebar scrolled: longest gap (ms) | 29.2 | 33.3 |

Typing and scrolling are unchanged within the runs' spread.

## A note's first frame (open)

In the batch, 0.2.3 opened a note given on the command line without drawing a frame:
- in all four `open-normal` runs, nothing was drawn in 5 s;
- in the `type-normal` and `scroll-normal` runs, the first frame came at 3044–3057 ms, right after the first scripted input at 3000 ms.

0.2.1, alternating with it, drew in about 0.5 s every time. The window itself was listed in about 0.5 s in both. Other scenarios that open a document (10,000 notes, the big files) drew normally on 0.2.3.

The recheck was inconclusive:
- At 03:25, 0.2.3 drew `open-normal` normally (392 and 446 ms), while a build of main (`f2cf62e1` plus later commits) drew nothing in two runs.
- From about 03:30, no build drew any frame in any scenario: 0.2.1 too, and the guides too. The display was no longer refreshing for the test windows, like the locked screen in the 2026-12-02 harness notes.

**Open:** whether a window that is not activated waits for an input before its first frame when it opens a note. The harness blocks activation; opening from the Finder activates the app, a `quiet open` from a terminal may not. Recheck with the screen awake, and if it holds, bisect 0.2.1..0.2.3.

## Memory

Footprint in MiB at the end of each run (median of 4–5):

| Scenario | 0.2.1 | 0.2.3 |
|---|---:|---:|
| Guides | 71.0 | 71.3 |
| 1,000 notes | 168.1 | 98.7 |
| 10,000 notes | 280.1 | 201.8 |
| Flat folder of 10,000 | 264.3 | 210.7 |
| A note | 146.1 | 72.2 |
| 100 MB Markdown | 1460 | 1431 |

0.2.3 is lower or level everywhere. The large drops come from frames that are no longer drawn while idle: these windows show no change after their content, and 0.2.1 kept drawing frames, along with their buffers. The 15,000-note comparison against 0.2.0 is in [docs/MEMORY.md](../MEMORY.md) (版本对比).

## Idle CPU after launch

Idle CPU over the last seconds of each run is 0.1% on 0.2.3 in every scenario. 0.2.1 sat at 0.5–2.6% after launching a library, a note or a big file.
