# Performance

How Ferrum (the Rust server) compares with the TypeScript reference (`t3 serve` at the [pinned commit](../README.md#parity-status)) on the same machine and the same workload. [`scripts/perf_compare.py`](../scripts/perf_compare.py) takes the measurements. CI runs it on every push to `main` and records the results on the [`perf-data` branch](https://github.com/ttulttul/Ferrum/tree/perf-data), whose README shows the latest numbers and the trend.

## Headline

CI writes this section from its measurements. It refreshes the section at most once a day (see [Tracking on main](#tracking-on-main)); the full record is on the [`perf-data` branch](https://github.com/ttulttul/Ferrum/tree/perf-data).

<!-- perf:begin (written by scripts/perf_compare.py --update-doc; edits here are replaced) -->

From the latest CI run, on a GitHub-hosted runner. A ratio above 1× favors Ferrum.

- Installed size: **2.7×** in Ferrum's favor (74.8 MiB against 203 MiB).
- Start to first RPC: **27.8×** in Ferrum's favor (69.1 ms <sub>(64.3–73.0)</sub> against 1919 ms <sub>(1900–2095)</sub>).
- Memory at idle (RSS): **12.3×** in Ferrum's favor (41.5 MiB <sub>(40.8–41.6)</sub> against 513 MiB <sub>(510–514)</sub>).
- CPU while idle (per 10 s): **2.0×** in Ferrum's favor (10.0 ms <sub>(0.00–20.0)</sub> against 20.0 ms <sub>(20.0–30.0)</sub>).
- CPU while idle, large database with clients (per 10 s): **9.0×** in Ferrum's favor (15.0 ms <sub>(10.0–20.0)</sub> against 135 ms <sub>(20.0–250)</sub>).
- Memory at idle, large database: **3.3×** in Ferrum's favor (156 MiB <sub>(156–157)</sub> against 514 MiB <sub>(513–514)</sub>).
- Peak memory, 3 clients opening long threads: **3.4×** in Ferrum's favor (380 MiB against 1284 MiB).
- GET / p99 while 3 clients open long threads: **30.1×** in Ferrum's favor (1.56 ms against 47.1 ms).
- Peak memory, Codex turns: **11.1×** in Ferrum's favor (58.9 MiB <sub>(58.7–60.4)</sub> against 651 MiB <sub>(633–653)</sub>).
- Peak memory, Claude turns: **11.2×** in Ferrum's favor (58.1 MiB <sub>(57.9–58.2)</sub> against 651 MiB <sub>(649–655)</sub>).
- Codex turns per second: **1.1×** in the reference's favor (6.09 /s <sub>(5.97–6.25)</sub> against 6.64 /s <sub>(6.21–7.04)</sub>).
- Claude turns per second: **1.1×** in the reference's favor (4.91 /s <sub>(4.88–5.00)</sub> against 5.19 /s <sub>(5.17–5.65)</sub>).
- CPU per Codex turn: **1.3×** in Ferrum's favor (188 ms <sub>(182–196)</sub> against 245 ms <sub>(230–261)</sub>).
- CPU per Claude turn: **1.2×** in Ferrum's favor (265 ms <sub>(260–266)</sub> against 328 ms <sub>(300–329)</sub>).
- RPC latency (p50 and p95 of 6 RPCs): from **1.4×** to **13.3×** (above 1× favors Ferrum).

Commit `3f40760c7898`, reference `2e830d77`, 2026-11-29T08:56:04Z, AMD EPYC 9V45 96-Core Processor (4 CPUs), Linux 7.0.0-1020-azure.

Ratio: how many times smaller, faster or lighter the Rust server is (the reference's median over Rust's, or Rust's over the reference's for turns per second). Medians, with the range in brackets.

| Measure | Rust | Reference | Ratio |
| --- | ---: | ---: | ---: |
| Installed size | 74.8 MiB | 203 MiB | **2.7×** |
| Start to first RPC | 69.1 ms <sub>(64.3–73.0)</sub> | 1919 ms <sub>(1900–2095)</sub> | **27.8×** |
| Memory at idle (RSS) | 41.5 MiB <sub>(40.8–41.6)</sub> | 513 MiB <sub>(510–514)</sub> | **12.3×** |
| CPU while idle (per 10 s) | 10.0 ms <sub>(0.00–20.0)</sub> | 20.0 ms <sub>(20.0–30.0)</sub> | **2.0×** |
| CPU while idle, large database with clients (per 10 s) | 15.0 ms <sub>(10.0–20.0)</sub> | 135 ms <sub>(20.0–250)</sub> | **9.0×** |
| Memory at idle, large database | 156 MiB <sub>(156–157)</sub> | 514 MiB <sub>(513–514)</sub> | **3.3×** |
| Peak memory, 3 clients opening long threads | 380 MiB | 1284 MiB | **3.4×** |
| GET / p99 while 3 clients open long threads | 1.56 ms | 47.1 ms | **30.1×** |
| Peak memory, Codex turns | 58.9 MiB <sub>(58.7–60.4)</sub> | 651 MiB <sub>(633–653)</sub> | **11.1×** |
| Peak memory, Claude turns | 58.1 MiB <sub>(57.9–58.2)</sub> | 651 MiB <sub>(649–655)</sub> | **11.2×** |
| Codex turns per second | 6.09 /s <sub>(5.97–6.25)</sub> | 6.64 /s <sub>(6.21–7.04)</sub> | **0.9×** |
| Claude turns per second | 4.91 /s <sub>(4.88–5.00)</sub> | 5.19 /s <sub>(5.17–5.65)</sub> | **0.9×** |
| CPU per Codex turn | 188 ms <sub>(182–196)</sub> | 245 ms <sub>(230–261)</sub> | **1.3×** |
| CPU per Claude turn | 265 ms <sub>(260–266)</sub> | 328 ms <sub>(300–329)</sub> | **1.2×** |
| server.getConfig p50 | 2.13 ms <sub>(2.04–2.25)</sub> | 3.04 ms <sub>(2.96–3.05)</sub> | **1.4×** |
| server.getConfig p95 | 2.22 ms <sub>(2.18–2.28)</sub> | 3.91 ms <sub>(3.52–4.17)</sub> | **1.8×** |
| server.getSettings p50 | 0.28 ms <sub>(0.26–0.30)</sub> | 0.40 ms <sub>(0.39–0.42)</sub> | **1.4×** |
| server.getSettings p95 | 0.32 ms <sub>(0.30–0.32)</sub> | 0.57 ms <sub>(0.54–0.57)</sub> | **1.8×** |
| orchestration.subscribeShell p50 | 1.07 ms <sub>(1.06–1.15)</sub> | 2.27 ms <sub>(2.20–2.49)</sub> | **2.1×** |
| orchestration.subscribeShell p95 | 1.18 ms <sub>(1.09–1.18)</sub> | 4.19 ms <sub>(3.98–4.56)</sub> | **3.6×** |
| orchestration.subscribeThread p50 | 2.80 ms <sub>(2.78–2.97)</sub> | 10.5 ms <sub>(9.67–11.1)</sub> | **3.8×** |
| orchestration.subscribeThread p95 | 2.92 ms <sub>(2.91–3.12)</sub> | 12.6 ms <sub>(12.1–13.2)</sub> | **4.3×** |
| orchestration.getThreadProjection p50 | 1.73 ms <sub>(1.60–1.81)</sub> | 7.52 ms <sub>(7.26–8.04)</sub> | **4.3×** |
| orchestration.getThreadProjection p95 | 1.79 ms <sub>(1.63–1.84)</sub> | 8.78 ms <sub>(8.57–9.69)</sub> | **4.9×** |
| orchestration.getTurnDiff p50 | 1.39 ms <sub>(1.36–1.44)</sub> | 16.9 ms <sub>(15.9–18.5)</sub> | **12.2×** |
| orchestration.getTurnDiff p95 | 1.43 ms <sub>(1.40–1.54)</sub> | 19.0 ms <sub>(17.6–21.2)</sub> | **13.3×** |

Installed size: Rust is one binary (74.8 MiB). The reference is Node (143.4 MiB), its bundle (23.1 MiB) and 21 external packages (143.2 MiB), 309.6 MiB in all; the table leaves out the 106.7 MiB of packages for features Rust lacks (local speech-to-text, Cursor turns).

Startup: 5 runs per server after one warm-up; idle measured over 10 s after 3 s. Latency: 3 servers each, 200 calls per RPC after 20 warm-up calls. Turns: 8 threads at once, 5 turns each, 3 runs.

### Trend

Ratios by commit for the last 10 runs, newest first. The [`perf-data` branch](https://github.com/ttulttul/Ferrum/tree/perf-data) has every run.

| Date | Commit | Installed size | Start to first RPC | Memory at idle (RSS) | CPU while idle (per 10 s) | CPU while idle, large database with clients (per 10 s) | Memory at idle, large database | Peak memory, 3 clients opening long threads | GET / p99 while 3 clients open long threads | Peak memory, Codex turns | Peak memory, Claude turns | Codex turns per second | Claude turns per second | CPU per Codex turn | CPU per Claude turn |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 2026-11-29 | `3f40760c` | 2.7× | 27.8× | 12.3× | 2.0× | 9.0× | 3.3× | 3.4× | 30.1× | 11.1× | 11.2× | 0.9× | 0.9× | 1.3× | 1.2× |
| 2026-11-28 | `26a4602c` | 2.7× | 33.5× | 12.6× | 3.0× | 0.7× | 3.2× | 2.7× | 9.8× | 10.8× | 11.5× | 0.9× | 0.9× | 1.2× | 1.1× |
| 2026-11-27 | `ee1ce42a` | 2.7× | 35.0× | 12.4× | 3.0× | 1.5× | 3.3× | 2.7× | 23.2× | 10.5× | 11.4× | 0.8× | 0.8× | 1.1× | 1.0× |
| 2026-11-26 | `efb86860` | 2.8× | 33.4× | 11.1× | 2.0× | 1.3× | 3.2× | 2.7× | 22.5× | 11.0× | 11.7× | 2.4× | 2.3× | 2.9× | 2.5× |
| 2026-11-25 | `f2145255` | 2.9× | 36.0× | 11.1× | 3.0× | – | – | – | – | 11.6× | 11.2× | 2.7× | 2.4× | 3.2× | 2.6× |
| 2026-11-24 | `8c0f3e67` | 2.9× | 31.7× | 11.2× | 0.3× | – | – | – | – | 10.6× | 11.2× | 2.4× | 1.9× | 3.0× | 2.5× |
| 2026-11-24 | `1bd449a3` | 2.9× | 33.5× | 11.2× | 0.2× | – | – | – | – | 11.0× | 11.1× | 2.4× | 2.2× | 2.9× | 2.4× |
| 2026-11-24 | `e2933272` | 3.0× | 35.5× | 11.1× | 3.1× | – | – | – | – | 10.8× | 11.2× | 1.7× | 1.8× | 2.1× | 2.0× |
| 2026-11-24 | `4b8d262f` | 3.0× | 26.8× | 11.3× | 0.2× | – | – | – | – | 10.8× | 11.1× | 2.5× | 2.3× | 3.1× | 2.6× |
| 2026-11-24 | `c68bda6c` | 2.9× | 35.7× | 11.1× | 2.8× | – | – | – | – | 11.3× | 11.3× | 1.8× | 1.6× | 2.2× | 1.9× |

<!-- perf:end -->

## Live trials on a real database

CI measures fake workloads on a small database. Five times, Ferrum also took over from the reference for 40 minutes on a 33 GB production database with about 7,000 threads, with real desktop clients connected and real agent threads at work, while an acceptance suite drove it. Each trial sampled the server process every 2 seconds (CPU as % of one core, resident memory, and `GET /` timed against a 2 s timeout). The reference was sampled on the same machine just before each one.

| Trial | Fixes it had | CPU mean / p95 | RSS mean / max | `GET /` mean / max, failures | What it found |
| --- | --- | ---: | ---: | ---: | --- |
| 1 | – | 38.8% / 50.0% | 2.08 / 2.23 GB | 18.7 ms / 2.0 s, 1 of 1,200 | 40% of a core while idle: every git, `ps` and `lsof` was started with `fork`, which copied the server's page tables (#311). Every git status stream polled git every 2 s on its own (#313). Threads read whole were never released (#316). |
| 2 | #311, #313, #316 | 1.97% / 8.5% | 1.19 / 2.18 GB | 1.4 ms / 1.2 s, 0 | Idle CPU fixed. |
| 3 | as 2 | 12.3% / 63.5% | 2.47 / 5.15 GB | 11.3 ms / 2.0 s, 5 of 1,199 | A 10 s stall and a 5 GB peak while clients opened long threads: each caller read the thread again, on the runtime workers, under the store lock (#337). A delta to a long thread cost tens of milliseconds, copying the whole thread several times (#340). |
| 4 | #337, #340 | 6.5% / 25.5% | 8.5 / 21.8 GB | 26.9 ms / 2.0 s, 13 of 1,053 | `t3_thread_list` across all projects read every thread whole before paging: 21.6 GB and a 5-minute stall of writes (#347). Every request now releases what it reads whole past 64 threads (#349). |
| 5 | #347, #349 | **1.64% / 6.5%** | **0.77 / 1.22 GB** | **0.65 ms / 0.41 s, 0 of 1,200** | Eight unbounded thread lists over about 7,150 threads, alongside attachment sends, held. |

The reference, on the same database just before each trial, averaged 1.3–6.7% of a core and 0.62–0.79 GB. In the fifth trial Ferrum used about a quarter of its CPU (1.6% against 6.7%), and its resident memory settled at 675 MB after the trial's peaks.

What each fix changed, as measured in its pull request:
- #311: idle CPU on a copy of that database, with two clients, went from 87–91% to 1.3–1.4% of a core.
- #313: two clients' git status streams on five folders: the server's own CPU went from 5.8–7.6% to 0.1–0.8%, and its git processes' from 17.7–21.3% to 0.1–3.1%.
- #316: RSS after opening and closing 300 long threads went from 2.96 GB (kept) to 0.77 GB once they had been idle.
- #337: three clients opening the eight longest threads: the peak went from 3.1 to 1.9 GB, and the slowest `GET /` from 5 s (timed out) to 12 ms.
- #340: a streamed delta to a 4.5 MB thread went from 87 ms to 1.9 ms.
- #347 and #349: listing 2,000 lazily read threads went from 1.9 s and 472 MB to 111 ms and 1 MB.

### Side by side on a copy of a real database

The reference (T3 0.1.12, the version that runs that database live) and Ferrum (`main` at 624501f, which includes #316, #337, #340, #347 and #349) were run one after the other on the same read-only online backup of a 33 GB production database with about 7,000 threads (7,173). Each server opened and closed the same 300 threads, then sat idle.

| RSS of the server process | Reference | Ferrum |
| --- | ---: | ---: |
| after start-up | 721 MiB | 694 MiB |
| peak while opening the 300 threads | **1,131 MiB** | **5,004 MiB** |
| idle, 1 minute after the last close | 609 MiB | 5,004 MiB |
| idle, 12 minutes after the last close | 559 MiB | 663 MiB |
| time to open and close the 300 threads | 31 s | 18 s |

**Method.**
- **Data:** the 300 threads with the most turn-item bytes, chosen once by SQL and given to both servers in the same order (largest first). They hold 3.65 GB of turn items, 89 MB of nodes and 10 MB of messages.
- **Setup:** each server ran in a fresh home holding only the copy and `settings.json`: no cloud link, environment credentials, secrets or relay state. It was started through `perf_compare.py`'s `Server` (desktop bootstrap, loopback only, provider CLIs hidden, every off-loopback request refused). Only one server ran at a time.
- **Steps:**
  1. 10 seconds after start-up, one client opened each thread in turn (`orchestration.subscribeThread` with the desktop's options, read to `synchronized`) and closed it, as #316 measured.
  2. Each server then idled for 12 minutes: Ferrum's 10-minute release window plus 2.
  3. RSS was sampled every 2 seconds throughout. The process tree's RSS matched the server's own within 3 MiB.
- **The copy:** the reference applied no migration (110 before and after), but it did write to the copy during its run. Ferrum ran on the copy as the reference left it, with the identical thread list (checked).

**What it shows.**
- **Opening:** Ferrum reads each thread it opens whole and keeps it until nothing has used it for 10 minutes (#316). Opening 300 of the largest threads therefore held about 4.3 GB more than the reference, which serves a thread's snapshot window from the database and keeps none of it.
- **Idle:** once the window passes, Ferrum returns to about the reference's footprint (663 against 559 MiB).
- **The live trial:** this is the 1.22 GB peak the fifth trial saw at a smaller scale.
- **Follow-up options (done below):** serve the bounded snapshot from the database without reading the thread whole, or release a thread soon after its last subscriber leaves. Either would bring Ferrum's peak down to the reference's.

**After the fixes.** The same test ran again on a fresh copy (in a fresh home), with the same isolation, the same 300 threads chosen the same way, and the same 12-minute idle. The reference ran once more on this copy, for a like-for-like comparison. One server ran at a time.

| RSS of the server process | Reference | Ferrum before | + snapshots not kept, start-up trim (#362) | + shell rows kept, not slim records (#363) |
| --- | ---: | ---: | ---: | ---: |
| after start-up | 660 MiB | 694 MiB | 707 MiB | **638 MiB** |
| peak while opening the 300 threads | 1,123 MiB | 5,004 MiB | 1,010 MiB | **938 MiB** |
| idle, 12 minutes after the last close | 536 MiB | 663 MiB | 645 MiB | **609 MiB** |
| time to open and close the 300 threads | 18 s | 18 s | 36 s | 36 s |

(The "before" column is the first comparison's, on the earlier copy.)

- **Opening:**
  - A thread's snapshot is now built from a read of the thread that is not kept, so the thread stays slim.
  - With the release of a thread soon after its last subscriber leaves (#361), a thread read whole for another reason no longer stays for 10 minutes either.
  - Ferrum's peak is now 16% below the reference's.
- **Idle:**
  - A slim thread keeps its shell row, worked out once, and its runs, instead of every slim record.
  - The allocator hands back what the start-up load freed.
  - Ferrum idles at 609 MiB, still 73 MiB (14%) above the reference.
  - What remains is mostly each thread's typed state, kept for every one of the 7,175 threads: its user messages, checkpoints, context transfers and provider state. Loading that lazily, as the projections already are, is the next step.
- **Opening is slower:** 36 against 18 seconds, because each snapshot now reads its thread from the database instead of memory. That's about 0.12 s a thread, for the largest threads of the database.

**Idle state as text, and the open time (#364).** A slim thread's shell row and runs, the only parts read from its slim records, are now kept as compact JSON text and parsed when read: as parsed values they took several times their text's size. On the copy, loading every thread's state went from 582 MB to 362 MB. The same test then ran on another fresh copy, with the copy dropped from the page cache before each server started, so both read it cold:

| RSS of the server process | Reference | Ferrum |
| --- | ---: | ---: |
| after start-up | 690 MiB | **497 MiB** |
| peak while opening the 300 threads | 1,018 MiB | **716 MiB** |
| idle, 12 minutes after the last close | 582 MiB | **425 MiB** |
| time to open and close the 300 threads | 51 s | 54 s |

- **Ferrum now uses less memory than the reference at every point:** 27% less at idle and 30% less at the peak.
- **Open time:** the 36 s against 18 s in the table above was a cache effect. Each detached snapshot's read took 130 ms from a cold page cache and 6.6 ms from a warm one, and the reference had run first on that copy, warming it. From the same cold start the two are within 6% (54 against 51 s). A short-lived cache of detached snapshots would only help the second open of the same thread, so it is not added.
- **Where the time goes:** the read is the cost (6.6 ms warm), then the window (6.3 ms) and the wire projection (2.3 ms). `open_cost_on_a_real_database` and `resident_cost_by_field`, ignored tests in this change, measure the two on any copy.

## What is measured

Each server runs alone, on a free loopback port, in its own temporary home. Both get the environment the parity suites use (`parity_harness.server_env`): no real provider CLI on `PATH` (and never `~/.local/bin` or an nvm directory), a login shell that reads only the temporary home's profile, no telemetry, and all HTTP(S) sent to the harness's refusing proxy. The script fails if any server ran without that proxy. Provider turns use the fake `codex` and `claude` CLIs from `tests/fixtures/providers`, so no model is called and nothing leaves the machine.

- **Installed size.** Rust: the release binary (`cargo build --release`, as built). Reference: what `t3 serve` needs to run: the Node binary, the production bundle (`apps/server/dist`, built with the reference's own `build:bundle`, without source maps), and the packages the bundle leaves external (the reference's own list in `scripts/lib/cli-external-packages.ts`) with every package they depend on. Native prebuilds for other platforms are not counted. The web client is left out on both sides, since the Rust server does not ship one. The table also leaves out the external packages for features Rust does not have (local speech-to-text and Cursor turns); the full figure is in the notes below the table.
- **Startup.** The time from launching the process to its first protocol answer (`GET /ws` returning 426), and to the first successful RPC: browser sign-in, a WebSocket, and `server.getConfig`. The first launch of each server warms the page cache and is not recorded.
- **Memory and CPU at idle.** Resident memory of the server and the helper processes it keeps (the fake CLIs are not counted), and the CPU the server process itself uses while idling (10 seconds by default, after a 3-second settle), given per 10 seconds. Processes it starts and reaps while idle are left out: they are the provider status probes, here the fake CLIs.
- **Idle CPU on a large database.** Each server seeds 2,000 threads through its own commands, stops, and starts again on that database. Two clients then hold open what a desktop window does: the shell, three threads each, VCS status and branch streams on the project's checkout, and local server discovery. Reported: the server process's own CPU while they idle (per 10 seconds) and its resident memory. CI fails the run if Rust's median is over 3% of one core (`--max-large-idle-cpu 3`). The results are still recorded first. This guards against work that grows with the database while clients are connected. Starting each git, `ps` or `lsof` with `fork` once cost a 33 GB database's server about 40% of a core at idle, because each fork copied its page tables.
- **Opening long threads.** Each server grows 8 threads with 8 turns each of 1 MiB messages (and, where the fake replays it, as much command output), and restarts on that database. Three clients then subscribe to all 8 at once, as desktop windows opening them do, while a sampler reads the server's resident memory and times `GET /` every 100 ms. Reported: the peak RSS and the `GET /` p99. CI fails the run if Rust's `GET /` p99 is over 300 ms (`--max-open-get-p99-ms 300`) or its peak RSS above the reference's (`--max-open-rss-ratio 1.0`). A long thread was once read from the database, and its snapshot built, on a runtime worker, once for every client that asked at the same time; on a 33 GB database that held up every request, a health check included, for ten seconds, and took the server past 5 GB. At CI's size each thread loads within a second from a warm page cache, so this section tracks memory and responsiveness; the stall itself is guarded by `stored_projection`'s unit tests.
- **Commit cost on a long thread.** `cargo test --release --lib commit_cost -- --ignored --nocapture` commits 200 streamed deltas to a thread of about 4.5 MB of turn items, with a live subscriber and a shell listener, and prints each phase's time (`commit_timing`). CI fails if the median delta takes more than 6 ms. A commit that changes a few records of a thread read from the database is planned, written and sent to live subscribers from those records alone (`shared_store::Partial`), and the thread's stored records are patched in place; whole projections were copied and diffed four times a commit before, 87 ms a delta against 1.9 ms now. A debug build plans every such commit both ways and checks they agree.
- **Listing the threads of a large database.** `cargo test --release --lib thread_list_on_a_large_database -- --ignored --nocapture` loads 2,000 threads lazily from a `statev2.sqlite` (32 command items of 4 KB each per thread) and calls `t3_thread_list` across all projects, with no limit, through the MCP tool call. CI fails if it takes a second or more, or grows the process's memory by 200 MB or more: a list once read every thread whole (1.9 s and 472 MB here, 21 GB on a real database). Every MCP call, RPC and HTTP request also releases, as it returns, the threads it read whole past 64 (`projection_eviction::bounded_reads`).
- **RPC latency.** p50 and p95 of client RPCs on one WebSocket, against a project with a thread that has run three Codex turns: `server.getConfig` (which carries the provider status), `server.getSettings`, `orchestration.subscribeShell` to its first snapshot (the project and thread lists), `orchestration.subscribeThread` to `synchronized` (opening a thread), `orchestration.getThreadProjection`, and `orchestration.getTurnDiff` for the first turn. Each RPC gets 20 unrecorded calls and then 200 timed ones.
- **Turn throughput.** 8 threads at once, each sending 5 messages one after another (each once the previous run has completed). A Claude thread runs its own CLI. Each Codex thread runs on its own Codex instance, so each has its own app-server, as each Claude thread has its own CLI. The fakes replay `codex_turn.json` and `claude_turn.json` (reasoning, streamed text, a command, a file change and token usage), with fresh ids for every turn, and without the half-second pause the parity fixtures leave before a tool call ends, so the server's work is what is timed. Reported: turns per second, the median time from sending a message to its run completing, CPU time (the server process and every helper it started, such as git, but not the fake CLIs), and the server's peak resident memory (`VmHWM`).

Every measurement runs several times: 5 startups, 3 latency servers, and 3 throughput runs per provider, alternating which server goes first. The tables give medians with the range. CI runners are noisy and differ from one another, so the headline is the ratio of the two medians from the same run: Rust's against the reference's, so a result above 1× is in Rust's favor. The absolute numbers come second.

### What it does not show

- The fake CLIs answer at once. Real turns are dominated by the model, so in practice the turn throughput ratio matters most when many threads run at once on a small machine.
- The reference also ships a native resource monitor helper in its release archive. It is not counted here.
- The measurements cover the server, not the web client.

### Where Rust is slower

Two rows of the headline favor the reference:

- **Turns per second** (about 0.9×). Ferrum's own throughput has not changed: 4.3–5.7 Codex turns per second in each CI run since 2026-11-26. The reference's rose when the pin moved: 1.9 turns per second at `fd0331c`, 7.1 at `44a53337` and 4.5–4.8 at `2e830d77`, so the ratio went from 2.4× to about 0.9×. Ferrum still uses less CPU per turn (1.1–1.2×). Its median turn takes longer (about 1.9 s against 1.6 s on the runner). The cause is not yet measured.
- **Idle CPU on a large database with clients** (0.7×: 15 against 10 ms per 10 s). Both are one or two of the 10 ms clock ticks the kernel counts CPU time in, so the measurement cannot tell them apart.

Fixed:

`server.getConfig` used to take longer in Rust: on every call it ran `git rev-parse` to decide whether to offer a scratch folder, and looked for editors and remote targets again. It now keeps those answers as the reference does: editors and remote targets for a minute, served stale while a refresh runs (`makeStaleWhileRevalidate`), and the git check for good once git has answered (`ManagedProjectFolders.ts`). On one machine, Rust's p50 went from 15.8 ms to 1.78 ms, against the reference's 2.6 ms.

Idle CPU used to be counted with the processes the server reaps while idle, which are the fake CLIs that stand in for provider status probes. Counted as the server's own time, Rust used about as much as the reference (80 ms against 83 ms per 10 s). Nearly all of it was the provider status scheduler: four times a second it re-read and parsed `settings.json`, filled in its secrets, and rebuilt every provider's row, to notice a change. It now skips a tick when the settings file, the secret files and the model catalog are unchanged and no check is due, which leaves about 7 ms per 10 s.

## Tracking on main

[`.github/workflows/perf.yml`](../.github/workflows/perf.yml) runs on pushes to `main` that change more than `README.md` or `docs/`, and on demand. It never runs on pull requests, and it is a separate workflow, so it cannot slow or block the parity shards.

It measures at most once a day. Its first step (`scripts/perf_gate.sh`) reads when this workflow's bot last refreshed the numbers in `docs/performance.md` on `main`: the last commit by `github-actions[bot]` whose message starts with "Refresh the performance numbers". If that was less than 24 hours ago, the job ends there, successfully, and says why. If there has never been one, or it was 24 hours ago or more, it measures. A hand edit of this file does not restart the clock, so a pull request that documents a performance change in it is still measured once it merges. A manual run can pass `force` to measure anyway. `scripts/perf_gate_test.sh` checks the decision both ways on a throwaway repository, and the parity workflow runs it on every pull request. Otherwise it:

1. fetches the reference at the commit `parity.yml` pins, installs it as the parity jobs do, and builds its production bundle;
2. builds the Rust server in release mode;
3. runs `scripts/perf_compare.py`, and shows the summary on the run's page;
4. uploads `perf.json` and `perf.md` as the run's artifact;
5. adds `perf.json` to the `perf-data` branch as `results/<date>-<commit>.json`, and regenerates that branch's `README.md` (`perf_compare.py --history`): the latest results and a table of the headline ratios for the last 30 runs;
6. rewrites the [Headline](#headline) section of this file from those results (`perf_compare.py --history … --update-doc`), and brings the change onto `main` through a pull request from the `perf-docs-update` branch, which the workflow merges itself.

Why a pull request: `main`'s ruleset requires every change to arrive through one, so the workflow cannot commit to it directly. The repository does not allow auto-merge, so the workflow merges the pull request itself as soon as it is open. The pull request changes only `docs/performance.md`, and nothing needs to check it. The parity and workers workflows create no run for a pull request that changes only that file. Without that filter, GitHub creates one for the bot's pull request, holds it for approval before any job starts, and it ends red, even though those workflows skip docs-only changes (#283). The merge is pushed with the workflow's `GITHUB_TOKEN`, and GitHub starts no workflow run for such a push. `perf.yml` also ignores `docs/**`. So the update cannot start another measurement, and there is no loop. This uses only the `GITHUB_TOKEN`; it needs the repository setting "Allow GitHub Actions to create and approve pull requests" (Settings → Actions → General). Without it, the measurement and the `perf-data` record still happen, and the step only warns.

The results live on their own branch. A push to `perf-data` triggers no workflow. Runs are queued, not cancelled, and a run whose push loses a race fetches the branch again and retries. The JSON keeps every sample, so a later change to the report can be applied to old runs.

## Running it locally

Build both servers, then run the script with a `PATH` that has neither `~/.local/bin` nor an nvm directory on it:

```bash
cargo build --locked --release
(cd REFERENCE/apps/server && node --run build:bundle)
python3 scripts/perf_compare.py \
  --original-command "node REFERENCE/apps/server/dist/bin.mjs" \
  --rust-command target/release/t3code-server \
  --reference-root REFERENCE \
  --json perf.json --markdown perf.md
```

`REFERENCE` is a checkout of the pinned commit, installed as in `parity.yml`. A full run takes about 7 minutes. `--only startup latency` (or `size`, `codex`, `claude`) runs part of it, the `--*-runs`, `--samples`, `--lanes` and `--turns` options change the workload, and `--keep` keeps each server's home and logs. `--history DIR` writes the trend table for a directory of result files.
