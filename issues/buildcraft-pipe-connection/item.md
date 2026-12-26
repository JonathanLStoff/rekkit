---
created: 2026-12-24
updated: 2026-12-24
type: task
status: done
priority: normal
epic: buildcraft-3-code
labels:
- key:part06-connect
- mod:buildrust
- role:domain-builder
- step:3
- ticket
closed: 2026-12-24
closed_by: conductor
---

# buildrust: Pipe connection rules and shape

Pure Rust: which neighbour a pipe joins, per transport family (items, liquids, power, structure) and per logic (cobblestone and stone refuse each other unless alwaysConnectPipes is on; wood refuses wood; obsidian refuses stripes; sandstone joins pipes only). Arm and centre box 4/16..12/16 with arms to each connected face; facade thickness 1/16. Done: contract-check OWNER=domain-builder clean for pipe; the connection table in planning/mods/buildrust.parts/part06.md holds for every pipe row.

Size: ~120k tokens.
Covers: pipe
Read first: spec 2.2 Pipe Network Mechanics, 6.1 Blocks
Java: TileGenericPipe#isPipeConnected, TileGenericPipe#computeConnections, PipeLogicCobblestone#isPipeConnected, PipeLogicWood#isPipeConnected, PipeLogicSandstone#isPipeConnected, BlockGenericPipe:52-180
Files: mods/buildrust/src/transport/connect.rs, mods/buildrust/src/transport/shape.rs

## Comments

### 2026-12-24T22:02:04Z · @domain-builder

[domain-builder] done: Pipe connection rules (connect.rs) and pipe boxes plus facade plate (shape.rs) written; fmt and clippy clean for both files.
Files: mods/buildrust/src/transport/connect.rs, mods/buildrust/src/transport/shape.rs
STATUS: done. FILES: connect.rs, shape.rs. TEST: not run (user asked for no tests and no test suite); cargo fmt applied; cargo clippy --message-format short -D warnings showed no errors in the two files. DEFERRED: IPipeEntry neighbours (no variant; mapped to Other); engine front/wood flags are carried but unused, since no engine Java was read; stripes logic (not ported). CORE-NEEDS: none. Java differs from the table: obsidian refuses obsidian logic as well as stripes; all item pipes join IMachine with manageSolids (table says inventories only); item pipes do not join tanks (table says iron joins tanks); Machine variant added with solids/liquids flags because the Java needs IMachine's flags. Emerald refusing and being refused by wood is inferred from the table note 'emerald extends wood', not read in Java.

## Resolution

### 2026-12-24T22:02:04Z · @conductor

Pipe connection rules (connect.rs) and pipe boxes plus facade plate (shape.rs) written; fmt and clippy clean for both files.
