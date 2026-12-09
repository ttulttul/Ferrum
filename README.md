# Performance results

The Rust server against the pinned reference, measured by scripts/perf_compare.py on each push to main (.github/workflows/perf.yml); docs/performance.md on main explains the method. One file per run is under results/. This file is generated: do not edit it.

## Latest

Commit `dc01c9f3c1db`, reference `2e830d77`, 2026-12-09T00:47:30Z, Intel(R) Xeon(R) 6975P-C (4 CPUs), Linux 7.0.0-1018-aws.

Ratio: how many times smaller, faster or lighter the Rust server is (the reference's median over Rust's, or Rust's over the reference's for turns per second). Medians, with the range in brackets.

| Measure | Rust | Reference | Ratio |
| --- | ---: | ---: | ---: |
| Installed size | 76.3 MiB | 203 MiB | **2.7×** |
| Start to first RPC | 58.7 ms <sub>(56.4–66.1)</sub> | 2001 ms <sub>(1991–2040)</sub> | **34.1×** |
| Memory at idle (RSS) | 42.0 MiB <sub>(41.4–42.6)</sub> | 511 MiB <sub>(509–515)</sub> | **12.2×** |
| CPU while idle (per 10 s) | 10.0 ms <sub>(0.00–10.0)</sub> | 20.0 ms <sub>(20.0–290)</sub> | **2.0×** |
| CPU while idle, large database with clients (per 10 s) | 15.0 ms <sub>(10.0–20.0)</sub> | 30.0 ms <sub>(20.0–40.0)</sub> | **2.0×** |
| Memory at idle, large database | 175 MiB <sub>(168–183)</sub> | 515 MiB <sub>(513–516)</sub> | **2.9×** |
| Peak memory, 3 clients opening long threads | 492 MiB | 1092 MiB | **2.2×** |
| GET / p99 while 3 clients open long threads | 1.78 ms | 35.3 ms | **19.8×** |
| Peak memory, Codex turns | 62.0 MiB <sub>(61.7–62.1)</sub> | 650 MiB <sub>(642–651)</sub> | **10.5×** |
| Peak memory, Claude turns | 58.7 MiB <sub>(57.6–59.4)</sub> | 655 MiB <sub>(651–656)</sub> | **11.2×** |
| Codex turns per second | 5.68 /s <sub>(5.67–5.71)</sub> | 7.36 /s <sub>(7.24–7.36)</sub> | **0.8×** |
| Claude turns per second | 4.48 /s <sub>(4.30–4.57)</sub> | 5.87 /s <sub>(5.79–5.87)</sub> | **0.8×** |
| CPU per Codex turn | 214 ms <sub>(211–214)</sub> | 220 ms <sub>(218–224)</sub> | **1.0×** |
| CPU per Claude turn | 299 ms <sub>(291–312)</sub> | 297 ms <sub>(293–298)</sub> | **1.0×** |
| server.getConfig p50 | 2.92 ms <sub>(2.85–2.94)</sub> | 3.92 ms <sub>(3.83–3.92)</sub> | **1.3×** |
| server.getConfig p95 | 3.25 ms <sub>(3.04–3.29)</sub> | 4.59 ms <sub>(4.52–4.67)</sub> | **1.4×** |
| server.getSettings p50 | 0.43 ms <sub>(0.43–0.44)</sub> | 0.58 ms <sub>(0.57–0.60)</sub> | **1.4×** |
| server.getSettings p95 | 0.46 ms <sub>(0.45–0.53)</sub> | 0.80 ms <sub>(0.74–0.81)</sub> | **1.8×** |
| orchestration.subscribeShell p50 | 1.50 ms <sub>(1.47–1.62)</sub> | 2.90 ms <sub>(2.88–2.95)</sub> | **1.9×** |
| orchestration.subscribeShell p95 | 1.79 ms <sub>(1.78–1.81)</sub> | 4.89 ms <sub>(4.84–5.46)</sub> | **2.7×** |
| orchestration.subscribeThread p50 | 4.95 ms <sub>(4.90–4.97)</sub> | 11.4 ms <sub>(11.4–11.6)</sub> | **2.3×** |
| orchestration.subscribeThread p95 | 5.47 ms <sub>(5.37–5.51)</sub> | 13.5 ms <sub>(13.4–13.8)</sub> | **2.5×** |
| orchestration.getThreadProjection p50 | 4.38 ms <sub>(4.26–4.40)</sub> | 9.58 ms <sub>(9.40–9.59)</sub> | **2.2×** |
| orchestration.getThreadProjection p95 | 4.58 ms <sub>(4.40–4.68)</sub> | 10.6 ms <sub>(10.4–10.8)</sub> | **2.3×** |
| orchestration.getTurnDiff p50 | 1.01 ms <sub>(1.01–1.02)</sub> | 14.2 ms <sub>(14.1–14.5)</sub> | **14.1×** |
| orchestration.getTurnDiff p95 | 1.18 ms <sub>(1.08–1.20)</sub> | 16.2 ms <sub>(15.9–16.4)</sub> | **13.8×** |

Installed size: Rust is one binary (76.3 MiB). The reference is Node (143.4 MiB), its bundle (23.1 MiB) and 21 external packages (143.2 MiB), 309.6 MiB in all; the table leaves out the 106.7 MiB of packages for features Rust lacks (local speech-to-text, Cursor turns).

Startup: 5 runs per server after one warm-up; idle measured over 10 s after 3 s. Latency: 3 servers each, 200 calls per RPC after 20 warm-up calls. Turns: 8 threads at once, 5 turns each, 3 runs.

## History

Ratios (Rust against the reference, higher is better for Rust) by commit, newest first.

| Date | Commit | Installed size | Start to first RPC | Memory at idle (RSS) | CPU while idle (per 10 s) | CPU while idle, large database with clients (per 10 s) | Memory at idle, large database | Peak memory, 3 clients opening long threads | GET / p99 while 3 clients open long threads | Peak memory, Codex turns | Peak memory, Claude turns | Codex turns per second | Claude turns per second | CPU per Codex turn | CPU per Claude turn |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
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
