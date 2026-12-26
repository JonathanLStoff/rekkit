---
created: 2026-12-24
updated: 2026-12-24
type: task
status: done
priority: normal
epic: buildcraft-3-code
labels:
- key:part06-extraction
- mod:buildrust
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@buildcraft-item-pipe']
closed: 2026-12-24
closed_by: conductor
---

# buildrust: Item extraction: wood, emerald, obsidian suction

Pure Rust extraction: wood pulls from the inventory in front, configure(50,1,64,1,64), 1 MJ per item moved and 1 MJ per empty tick; emerald pulls through selective inventories with 9 round-robin filter slots, stack count MJ per extract; obsidian configure(25,1,64,1,256), tries distances 1..4, idle 1 MJ, distance MJ per item, sucks items and minecarts (minecarts at distance 1), sucking box per getSuckingBox. Energy comes from the MjReceiver store of the pipe (crates/rekkit_hooks/src/power.rs). Done: contract-check OWNER=domain-builder-pro clean for the three; their level 3 scenarios for cost per item pass.

Size: ~150k tokens.
Covers: pipe_items_wood, pipe_items_emerald, pipe_items_obsidian, pipe_extraction
Read first: spec 6.3 Features (subsystems), 2.1 Energy System
Java: PipeItemsWood:65-97, PipeItemsWood:169-182, PipeItemsEmerald:50-68, PipeItemsObsidian:55-162, PipeItemsObsidian:231-252
Files: mods/buildrust/src/transport/extract.rs, mods/buildrust/src/transport/suck.rs

## Resolution

### 2026-12-24T22:18:29Z · @conductor

extract.rs and suck.rs, from the Java. The old two and three slot inventories are left to the side's own slots. Scenarios come with the item glue.
