# Source2Rust benchmarks

| Test setup | 24 December 2026 |
| --- | --- |
| Build | Source2Rust `0.2.1.199` (local release build), Rust 1.100.1 |
| Server | CS2 build 2000955, Metamod 2.0.0-dev+1494, Dust II, Linux x64 (Docker on WSL2) |
| Hardware | AMD Ryzen 9 9950X3D, 4 logical CPUs and 12 GiB RAM per server |

## SDK workloads

Each of the five 30-second runs started on a fresh Dust II map with one human player and 31 stress bots. For each workload, the profiler measured the average time per batch on the game thread. The table shows the median and range of those five averages.

| Workload | Ops/batch | Median/batch | Range of run means |
| --- | ---: | ---: | ---: |
| Create 1024 entities | 1,024 | 2.79 ms | 2.74 ms - 4.79 ms |
| Spawn 1024 entities | 1,024 | 3.08 ms | 2.53 ms - 3.48 ms |
| Schema Write + Update (1024 entities) | 1,024 | 315 µs | 279 µs - 364 µs |
| Schema Read (1024 entities) | 1,024 | 328 µs | 301 µs - 390 µs |
| Virtual Calls (teleport 1024 entities) | 1,024 | 247 µs | 225 µs - 527 µs |
| Despawn entity (1 entity) | 1 | 502 ns | 459 ns - 557 ns |
| Get Game Rules | 1 | 5.24 µs | 5.14 µs - 5.3 µs |
| Teleport All Game Entities | 508 - 520 | 657 µs | 645 µs - 660 µs |
| Find ConVar | 1 | 4.11 µs | 4.1 µs - 4.32 µs |
| Read ConVar (1024 times) | 1,024 | 5.35 µs | 5.3 µs - 5.44 µs |
| Write ConVar (1024 times) | 1,024 | 170 µs | 169 µs - 171 µs |
| Replicate ConVar to Client (1024 times) | 1,024 | 374 µs | 370 µs - 377 µs |
| Fire Game Event to Players | 1 | 37.7 µs | 36.6 µs - 39 µs |
| Send NetMessage to All Players | 1 | 32.5 µs | 32 µs - 33.3 µs |
| CMsgSosStartSoundEvent Add All Recipients (Server sends NetMessage, 1024 times) | 1,024 | 4.74 µs | 4.65 µs - 4.89 µs |
| CCLCMsg_Move Simulate Data (Server receives NetMessage, 1024 times) | 1,024 | 387 µs | 385 µs - 413 µs |

The game event targets the human player. The `CCLCMsg_Move` workload hex-encodes incoming movement data, so its cost varies with payload size.

## Sys calls

Median and p95 of time per operation across 155 batches per row (31 per run). Each run excluded five warm-up rounds.

| Operation | Ops/batch | Median/op | p95/op |
| --- | ---: | ---: | ---: |
| Connect and drop an SDK handle | 64 | 290 ns | 426 ns |
| First `EngineServer::is_recording` call on a fresh handle | 64 | 241 ns | 288 ns |
| Cached `EngineServer::is_recording` | 1,024 | 8.01 ns | 9.73 ns |
| Cached `raw::engine_server::is_recording` | 1,024 | 8.03 ns | 11 ns |
| Resolve an active entity handle | 1,024 | 5.94 ns | 7.72 ns |
| Read `Vector::x` | 1,024 | 5.68 ns | 6.83 ns |
| Write `Vector::set_x` | 1,024 | 5.27 ns | 5.86 ns |

## Server memory

Whole-process RSS in MiB, sampled once per second on four fresh servers per configuration. Each run used 10 seconds with no players, then 30 seconds with bots. The table reports medians across runs, using the last 15 seconds for steady load and all 30 seconds for the peak.

| Configuration | Empty | 30 stress bots | Range of bot-load medians | Median peak with bots |
| --- | ---: | ---: | ---: | ---: |
| CS2 only | 879.2 | 1,077.0 | 1,059.1 - 1,087.4 | 1,105.4 |
| CS2 + Metamod | 884.0 | 1,091.6 | 1,072.3 - 1,104.8 | 1,115.4 |
| CS2 + Metamod + Source2Rust | 886.9 | 1,077.3 | 1,057.7 - 1,116.7 | 1,099.8 |
| CS2 + Metamod + Source2Rust (Sys installed, unused) | 886.5 | 1,087.3 | 1,071.8 - 1,104.0 | 1,108.2 |

Bot-load ranges for Metamod alone and Metamod with Source2Rust overlap. Whole-process RSS includes variation in CS2 memory use.

`sdk-cs2.so` stayed unloaded in all four runs with Sys installed but unused. In four separate runs, its median RSS was **4.2 MiB** at first connection and **4.5 MiB** 30–32 seconds after the Sys workload.
