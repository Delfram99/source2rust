# Sources

Type normalization, class selection, exclusions and network class roots are adapted from
[CounterStrikeSharp.SchemaGen](https://github.com/roflmuffin/CounterStrikeSharp/tree/28360939d676101ae544eb7fc954fa46131e27da/managed/CounterStrikeSharp.SchemaGen).
Rust port for Source2Rust, 2026-09-06. Header parsing, Rust emission and file handling are implemented for this project.

CounterStrikeSharp is copyright Michael (Roflmuffin) Wilson and contributors.
Its original [license notice](licenses/CounterStrikeSharp/LICENSE), [GPLv3](licenses/CounterStrikeSharp/LICENSE.GPL3)
and [MIT license](licenses/CounterStrikeSharp/LICENSE.MIT) are preserved here. This port is distributed under the project's GPL-3.0-only license.

The upstream generator includes this notice:

> This project has been copied & modified from the demofile-net project under the MIT license.
> See ACKNOWLEDGEMENTS file for more information.
> https://github.com/saul/demofile-net

The relevant acknowledgement is preserved in [demofile-net-LICENSE](licenses/demofile-net-LICENSE),
including Copyright (c) 2023 Saul Rennison and the complete MIT terms.

Schema data comes from [SteamTracking/GameTracking-CS2](https://github.com/SteamTracking/GameTracking-CS2/tree/master/DumpSource2/schemas).
The exact source revision is recorded in the generated `mod.rs`.
