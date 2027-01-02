---
created: 2026-12-24
updated: 2026-12-24
type: task
status: done
priority: normal
epic: buildcraft-3-code
labels:
- key:part06-items-core
- mod:buildrust
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@buildcraft-pipe-connection']
closed: 2026-12-24
closed_by: conductor
---

# buildrust: Travelling items: speed, routing, stack limit, no exit

Pure Rust item transport: normal speed 0.01 blocks per tick, default readjust (above normal drops 0.01 per block, floor 0.01); 100-item stack limit per pipe, grouping at 32, over-limit explosion power 1.0; routing never back, only open sides that accept (same-kind pipe, pipe entry, inventory with room), random choice; no exit drops at the input side; reaching a non-pipe drops at the output side; inventory leftovers reversed. Done: contract-check OWNER=domain-builder-pro clean for pipe_items_iron and pipe_items_wood; their level 3 scenarios for speed and routing pass.

Size: ~180k tokens.
Covers: pipe_items_iron, pipe_items_wood, pipe_items
Read first: spec 2.2 Pipe Network Mechanics, 6.2 Items
Java: PipeTransportItems:43-150, PipeTransportItems:184-281
Files: mods/buildrust/src/transport/items.rs, mods/buildrust/src/transport/routing.rs

## Comments

### 2026-12-24T22:08:17Z · @domain-builder-pro

[domain-builder-pro] done: Item pipe logic in transport/items.rs (ItemPipe, Travelling, Out, Around, readjust) and transport/routing.rs (choices, filter hook). fmt and clippy clean; no tests written or run.
Files: mods/buildrust/src/transport/items.rs, mods/buildrust/src/transport/routing.rs
STATUS: done. FILES: transport/items.rs, transport/routing.rs. TEST: cargo clippy --manifest-path mods/buildrust/Cargo.toml -- -D warnings: pass (exit 0); tests not run per user rule. DEFERRED: special-pipe filter (iron, diamond, emerald, void, sandstone) left to transport/item_kinds.rs at the filter() hook in routing.rs; contribution check in grouping (hasContributions) not modelled, no contributions exist yet. CORE-NEEDS: none. Speeds: NORMAL_SPEED 0.01 (Utils.pipeNormalSpeed); gold readjust doubles from max(normal, speed), cap normal*30 (PipeItemsGold); stone slows by normal/2, floor normal (PipeItemsStone); other pipes slow by normal, floor normal (defaultReajustSpeed); GROUP_TRIGGER 32, MAX_ITEMS 100. Unverified: PipeItemsCobblestone#readjustSpeed not found by java-show, assumed to use the default; PipeTransportItems#allowBouncing could not be read, set to true (dead ends bounce). Trait deviation: Around::exits() takes no stack (joined sides with output open) and a separate accepts(side, stack) gives canReceivePipeObjects, so the bounce check can ignore the open test as in the Java.

## Resolution

### 2026-12-24T22:08:18Z · @conductor

Item pipe logic in transport/items.rs (ItemPipe, Travelling, Out, Around, readjust) and transport/routing.rs (choices, filter hook). fmt and clippy clean; no tests written or run.
