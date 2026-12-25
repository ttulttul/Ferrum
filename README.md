# Performance results

The Rust server against the pinned reference, measured by scripts/perf_compare.py on each push to main (.github/workflows/perf.yml); docs/performance.md on main explains the method. One file per run is under results/. This file is generated: do not edit it.

## Latest

Commit `008621ef796f`, reference `60731df4`, 2026-12-25T14:15:50Z, AMD EPYC 7763 64-Core Processor (4 CPUs), Linux 7.0.0-1020-azure.

Ratio: how many times smaller, faster or lighter the Rust server is (the reference's median over Rust's, or Rust's over the reference's for turns per second). Medians, with the range in brackets.

| Measure | Rust | Reference | Ratio |
| --- | ---: | ---: | ---: |
| Installed size | 85.6 MiB | 503 MiB | **5.9×** |
| Start to first RPC | 109 ms <sub>(104–118)</sub> | 2835 ms <sub>(2828–2843)</sub> | **25.9×** |
| Memory at idle (RSS) | 46.7 MiB <sub>(45.9–47.0)</sub> | 445 MiB <sub>(444–447)</sub> | **9.5×** |
| CPU while idle (per 10 s) | 10.0 ms <sub>(0.00–20.0)</sub> | 20.0 ms <sub>(20.0–20.0)</sub> | **2.0×** |
| CPU while idle, large database with clients (per 10 s) | 15.0 ms <sub>(10.0–20.0)</sub> | 25.0 ms <sub>(20.0–30.0)</sub> | **1.7×** |
| Memory at idle, large database | 173 MiB <sub>(158–188)</sub> | 446 MiB <sub>(445–447)</sub> | **2.6×** |
| Peak memory, 3 clients opening long threads | 324 MiB | 493 MiB | **1.5×** |
| GET / p99 while 3 clients open long threads | 1.87 ms | 36.7 ms | **19.6×** |
| Peak memory, Codex turns | 65.8 MiB <sub>(65.5–66.9)</sub> | 581 MiB <sub>(578–583)</sub> | **8.8×** |
| Peak memory, Claude turns | 63.4 MiB <sub>(63.4–64.2)</sub> | 587 MiB <sub>(585–591)</sub> | **9.3×** |
| Codex turns per second | 4.18 /s <sub>(4.03–4.20)</sub> | 4.86 /s <sub>(4.82–4.88)</sub> | **0.9×** |
| Claude turns per second | 3.26 /s <sub>(3.24–3.30)</sub> | 4.41 /s <sub>(4.38–4.43)</sub> | **0.7×** |
| CPU per Codex turn | 290 ms <sub>(287–304)</sub> | 330 ms <sub>(326–331)</sub> | **1.1×** |
| CPU per Claude turn | 347 ms <sub>(343–350)</sub> | 363 ms <sub>(362–364)</sub> | **1.0×** |
| server.getConfig p50 | 3.83 ms <sub>(3.75–3.84)</sub> | 5.27 ms <sub>(5.27–5.37)</sub> | **1.4×** |
| server.getConfig p95 | 3.95 ms <sub>(3.83–3.96)</sub> | 6.57 ms <sub>(6.27–6.61)</sub> | **1.7×** |
| server.getSettings p50 | 0.59 ms <sub>(0.58–0.60)</sub> | 0.67 ms <sub>(0.67–0.68)</sub> | **1.1×** |
| server.getSettings p95 | 0.62 ms <sub>(0.62–0.63)</sub> | 0.84 ms <sub>(0.78–0.92)</sub> | **1.4×** |
| orchestration.subscribeShell p50 | 1.87 ms <sub>(1.83–1.90)</sub> | 3.80 ms <sub>(3.77–3.89)</sub> | **2.0×** |
| orchestration.subscribeShell p95 | 1.95 ms <sub>(1.93–2.05)</sub> | 5.63 ms <sub>(5.40–6.11)</sub> | **2.9×** |
| orchestration.subscribeThread p50 | 5.88 ms <sub>(5.79–5.88)</sub> | 11.3 ms <sub>(11.1–11.7)</sub> | **1.9×** |
| orchestration.subscribeThread p95 | 6.02 ms <sub>(6.01–6.10)</sub> | 13.6 ms <sub>(13.5–13.9)</sub> | **2.3×** |
| orchestration.getThreadProjection p50 | 5.43 ms <sub>(5.35–5.45)</sub> | 10.1 ms <sub>(9.57–10.1)</sub> | **1.9×** |
| orchestration.getThreadProjection p95 | 5.57 ms <sub>(5.43–5.82)</sub> | 11.4 ms <sub>(11.1–11.5)</sub> | **2.0×** |
| orchestration.getTurnDiff p50 | 1.74 ms <sub>(1.73–1.76)</sub> | 23.8 ms <sub>(23.7–24.2)</sub> | **13.7×** |
| orchestration.getTurnDiff p95 | 1.79 ms <sub>(1.79–1.84)</sub> | 26.7 ms <sub>(26.6–28.1)</sub> | **14.9×** |

Installed size: Rust is one binary (85.6 MiB). The reference is Node (145.8 MiB), its bundle (15.2 MiB) and 40 external packages (444.1 MiB), 605.1 MiB in all; the table leaves out the 102.0 MiB of packages for features Rust lacks (local speech-to-text, Cursor turns).

Startup: 5 runs per server after one warm-up; idle measured over 10 s after 3 s. Latency: 3 servers each, 200 calls per RPC after 20 warm-up calls. Turns: 8 threads at once, 5 turns each, 3 runs.

## History

Ratios (Rust against the reference, higher is better for Rust) by commit, newest first.

| Date | Commit | Installed size | Start to first RPC | Memory at idle (RSS) | CPU while idle (per 10 s) | CPU while idle, large database with clients (per 10 s) | Memory at idle, large database | Peak memory, 3 clients opening long threads | GET / p99 while 3 clients open long threads | Peak memory, Codex turns | Peak memory, Claude turns | Codex turns per second | Claude turns per second | CPU per Codex turn | CPU per Claude turn |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 2026-12-25 | `008621ef` | 5.9× | 25.9× | 9.5× | 2.0× | 1.7× | 2.6× | 1.5× | 19.6× | 8.8× | 9.3× | 0.9× | 0.7× | 1.1× | 1.0× |
| 2026-12-09 | `dc01c9f3` | 2.7× | 34.1× | 12.2× | 2.0× | 2.0× | 2.9× | 2.2× | 19.8× | 10.5× | 11.2× | 0.8× | 0.8× | 1.0× | 1.0× |
| 2026-12-02 | `c2578209` | 2.7× | 34.4× | 12.2× | 3.0× | 11.7× | 3.5× | 2.6× | 19.8× | 10.6× | 10.9× | 1.0× | 0.9× | 1.3× | 1.1× |
| 2026-12-01 | `bc1c686c` | 2.7× | 28.4× | 12.1× | – | 1.5× | 2.8× | 3.1× | 15.7× | 10.8× | 10.8× | 1.0× | 1.0× | 1.4× | 1.3× |
| 2026-11-30 | `9f77551c` | 2.7× | 33.8× | 12.2× | 2.0× | 1.0× | 3.5× | 3.2× | 55.9× | 11.0× | 11.3× | 0.8× | 0.8× | 1.0× | 1.0× |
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
| 2026-11-24 | `480c4073` | 2.9× | 35.3× | 11.2× | 3.9× | – | – | – | – | 10.9× | 11.3× | 1.7× | 1.6× | 2.1× | 1.9× |
| 2026-11-24 | `52b62924` | 3.0× | 36.2× | 11.1× | 3.1× | – | – | – | – | 11.0× | 11.2× | 1.7× | 1.6× | 2.1× | 1.9× |
| 2026-11-24 | `e10f06d2` | 3.0× | 36.4× | 11.1× | 3.2× | – | – | – | – | 11.0× | 11.2× | 1.8× | 1.7× | 2.2× | 1.9× |
| 2026-11-24 | `00b0e0d7` | 3.0× | 31.2× | 11.2× | 0.3× | – | – | – | – | 11.0× | 11.2× | 2.7× | 2.8× | 3.1× | 3.0× |
| 2026-11-24 | `ec02f406` | 3.0× | 31.1× | 11.3× | 2.6× | – | – | – | – | 11.0× | 11.3× | 3.2× | 3.0× | 3.7× | 3.1× |
