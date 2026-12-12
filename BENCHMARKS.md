# Source2Rust benchmarks

| Test setup | 12 December 2026 |
| --- | --- |
| Build | Source2Rust `66ae88a0`, Rust 1.100.1 (release) |
| Server | CS2 build 2000951, Dust II, Linux x64 (Docker on WSL2) |
| Hardware | AMD Ryzen 9 9950X3D, 4 logical CPUs, 12 GiB RAM |

## SDK workloads

Five 30-second runs with one player and 31 stress bots yielded **43.8 to 45.2 ticks/s** under load. Each run contributed its mean game-thread time per batch.

| Workload | Ops/batch | Median/batch | Range of run means |
| --- | ---: | ---: | ---: |
| Create 1024 entities | 1,024 | 3.62 ms | 2.84 ms - 4.43 ms |
| Spawn 1024 entities | 1,024 | 3.15 ms | 2.51 ms - 3.64 ms |
| Schema Write + Update (1024 entities) | 1,024 | 316 µs | 258 µs - 361 µs |
| Schema Read (1024 entities) | 1,024 | 363 µs | 342 µs - 528 µs |
| Virtual Calls (teleport 1024 entities) | 1,024 | 290 µs | 217 µs - 373 µs |
| Despawn entity (1 entity) | 1 | 484 ns | 452 ns - 610 ns |
| Get Game Rules | 1 | 5.54 µs | 5.52 µs - 5.82 µs |
| Teleport All Game Entities | 502 - 513 | 663 µs | 660 µs - 700 µs |
| Find ConVar | 1 | 3.87 µs | 3.75 µs - 4.09 µs |
| Read ConVar (1024 times) | 1,024 | 5.23 µs | 5.17 µs - 5.31 µs |
| Write ConVar (1024 times) | 1,024 | 180 µs | 179 µs - 182 µs |
| Replicate ConVar to Client (1024 times) | 1,024 | 439 µs | 433 µs - 441 µs |
| Fire Game Event to Players | 1 | 27.5 µs | 25.7 µs - 29.1 µs |
| Send NetMessage to All Players | 1 | 34 µs | 32.5 µs - 35.8 µs |
| CMsgSosStartSoundEvent Add All Recipients (Server sends NetMessage, 1024 times) | 1,024 | 4.82 µs | 4.66 µs - 4.89 µs |
| CCLCMsg_Move Simulate Data (Server receives NetMessage, 1024 times) | 1,024 | 620 µs | 603 µs - 628 µs |

## Sys calls

Median and p95 of the average time per operation across 155 batches per row, excluding warm-up.

| Operation | Ops/batch | Median/op | p95/op |
| --- | ---: | ---: | ---: |
| Connect and drop an SDK handle | 64 | 251 ns | 378 ns |
| First `EngineServer::is_recording` call on a fresh handle | 64 | 302 ns | 418 ns |
| Cached `EngineServer::is_recording` | 1,024 | 7.96 ns | 12.1 ns |
| Cached `raw::engine_server::is_recording` | 1,024 | 8.06 ns | 12.4 ns |
| Resolve an active entity handle | 1,024 | 5.79 ns | 8.38 ns |
| Read `Vector::x` | 1,024 | 5.15 ns | 6 ns |
| Write `Vector::set_x` | 1,024 | 5.17 ns | 5.88 ns |

## Server memory

Whole-process RSS in MiB, sampled once per second. Values are medians across four fresh servers per configuration. Each run used the final 15 seconds of a 30-second bot session for its median and all 30 seconds for its peak.

| Configuration | Empty | 30 stress bots | Range of bot-load medians | Peak with bots |
| --- | ---: | ---: | ---: | ---: |
| CS2 only | 874.6 | 1,083.9 | 1,059.0 - 1,089.2 | 1,116.9 |
| CS2 + Metamod | 871.2 | 1,086.8 | 1,050.6 - 1,101.7 | 1,126.5 |
| CS2 + Metamod + Source2Rust | 878.1 | 1,065.3 | 1,058.5 - 1,079.4 | 1,128.7 |
| CS2 + Metamod + Source2Rust (Sys installed, unused) | 881.4 | 1,084.7 | 1,066.2 - 1,111.9 | 1,135.8 |

With 30 bots, RSS was lower with Source2Rust in three of four [paired runs](docs/content/docs/benchmarks.mdx#comparing-metamod-and-source2rust) and higher in one. The difference between the two medians does not establish a memory saving.

`sdk-cs2.so` remained unloaded in all four runs with Sys installed but unused. In four separate runs, its median RSS was **4.0 MiB** at first connection and **4.2 MiB** after the Sys workload and recovery.

