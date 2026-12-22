# Source2Rust benchmarks

| Test setup | 22 December 2026 |
| --- | --- |
| Build | Source2Rust `0.2.0.187` (local release build), Rust 1.100.1 |
| Server | CS2 build 2000954, Metamod 2.0.0-dev+1494, Dust II, Linux x64 (Docker on WSL2) |
| Hardware | AMD Ryzen 9 9950X3D, 4 logical CPUs and 12 GiB RAM per server |

## SDK workloads

Each of five 30-second runs started on a fresh Dust II map with one player and 31 stress bots. The profiler recorded **43.5 to 46.8 ticks/s** under load. The table shows the median and range of the five mean game-thread times per batch.

| Workload | Ops/batch | Median/batch | Range of run means |
| --- | ---: | ---: | ---: |
| Create 1024 entities | 1,024 | 4.11 ms | 3.55 ms - 4.2 ms |
| Spawn 1024 entities | 1,024 | 2.88 ms | 2.28 ms - 3.89 ms |
| Schema Write + Update (1024 entities) | 1,024 | 320 µs | 273 µs - 371 µs |
| Schema Read (1024 entities) | 1,024 | 376 µs | 354 µs - 395 µs |
| Virtual Calls (teleport 1024 entities) | 1,024 | 239 µs | 229 µs - 345 µs |
| Despawn entity (1 entity) | 1 | 441 ns | 423 ns - 586 ns |
| Get Game Rules | 1 | 5.54 µs | 5.04 µs - 5.61 µs |
| Teleport All Game Entities | 505 - 517 | 634 µs | 623 µs - 681 µs |
| Find ConVar | 1 | 3.71 µs | 3.49 µs - 3.94 µs |
| Read ConVar (1024 times) | 1,024 | 4.69 µs | 4.51 µs - 5.05 µs |
| Write ConVar (1024 times) | 1,024 | 164 µs | 160 µs - 176 µs |
| Replicate ConVar to Client (1024 times) | 1,024 | 447 µs | 426 µs - 463 µs |
| Fire Game Event to Players | 1 | 33.2 µs | 28.1 µs - 34 µs |
| Send NetMessage to All Players | 1 | 31.5 µs | 28.2 µs - 32.1 µs |
| CMsgSosStartSoundEvent Add All Recipients (Server sends NetMessage, 1024 times) | 1,024 | 4.6 µs | 4.46 µs - 4.84 µs |
| CCLCMsg_Move Simulate Data (Server receives NetMessage, 1024 times) | 1,024 | 430 µs | 322 µs - 651 µs |

The game event targets the human player. The `CCLCMsg_Move` workload hex-encodes incoming movement data, so its cost varies with payload size.

## Sys calls

Median and p95 of time per operation across 155 batches per row (31 per run). Each run excluded five warm-up rounds.

| Operation | Ops/batch | Median/op | p95/op |
| --- | ---: | ---: | ---: |
| Connect and drop an SDK handle | 64 | 259 ns | 388 ns |
| First `EngineServer::is_recording` call on a fresh handle | 64 | 294 ns | 391 ns |
| Cached `EngineServer::is_recording` | 1,024 | 8.07 ns | 12 ns |
| Cached `raw::engine_server::is_recording` | 1,024 | 8.02 ns | 11.8 ns |
| Resolve an active entity handle | 1,024 | 5.59 ns | 7.91 ns |
| Read `Vector::x` | 1,024 | 5.04 ns | 5.5 ns |
| Write `Vector::set_x` | 1,024 | 5.01 ns | 5.62 ns |

## Server memory

Whole-process RSS in MiB, sampled once per second on four fresh servers per configuration. Each run used 10 seconds with no players, then 30 seconds with bots. The table reports medians across runs, using the last 15 seconds for steady load and all 30 seconds for the peak.

| Configuration | Empty | 30 stress bots | Range of bot-load medians | Median peak with bots |
| --- | ---: | ---: | ---: | ---: |
| CS2 only | 938.6 | 1,084.7 | 1,059.9 - 1,107.0 | 1,087.0 |
| CS2 + Metamod | 926.7 | 1,087.8 | 1,067.5 - 1,102.2 | 1,092.9 |
| CS2 + Metamod + Source2Rust | 940.7 | 1,093.0 | 1,052.9 - 1,112.3 | 1,097.8 |
| CS2 + Metamod + Source2Rust (Sys installed, unused) | 944.6 | 1,119.8 | 1,109.2 - 1,132.0 | 1,121.6 |

Bot-load ranges for Metamod alone and Metamod with Source2Rust overlap. Whole-process RSS includes variation in CS2 memory use.

`sdk-cs2.so` stayed unloaded in all four runs with Sys installed but unused. In four separate runs, its median RSS was **4.0 MiB** at first connection and **4.2 MiB** 30–32 seconds after the Sys workload.
