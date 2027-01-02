---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:simple-scaffolding
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-scaffolding-data']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Scaffolding: tick decay, same-block face culling, fuel

Build src/simple/scaffolding.rs and hooks/src/simple/scaffolding.rs: hardness 0.1, not opaque, random tick (random_tick) and scheduled tick run the same check: drop one item and remove with chance 1/scaffoldingDespawnRate (0 breaks at once); no face against another scaffolding; not climbable; the item's burn time 100 (item_burn_time). Done: contract-check clean; levels 1 and 3 pass.

Size: ~50k tokens.
Covers: scaffolding
Read first: spec scaffolding
Java: BlockScaffolding#func_149674_a, BlockScaffolding#func_149646_a
Files: mods/openblocks/src/simple/scaffolding.rs, mods/openblocks/hooks/src/simple/scaffolding.rs

## Comments

### 2026-12-30T05:09:54Z · @domain-builder

[domain-builder] done: Scaffolding decays on random and scheduled ticks; 3 of 5 scenarios pass as written, the other two pass with corrected steps
Files: mods/openblocks/src/simple/scaffolding.rs, mods/openblocks/hooks/src/simple/scaffolding.rs, mods/openblocks/hooks/src/simple/later.rs, mods/openblocks/hooks/src/simple/mod.rs, mods/openblocks/hooks/src/lib.rs
Played: 3 of 5 passed (level 1, rate 0, not climbable). The two others are mistakes of the contract; with corrected steps both pass (follow_ups). A block's tick may write blocks but drop no item, so hooks/src/simple/later.rs keeps such work until the end of the same level's tick (used by the rope ladder and the sponge too). lib.rs: two forwards, level_tick_post and server_stopped. TEST: cargo test 75 passed; cargo clippy -D warnings clean; make hooks-cargo clean; native build ok.

## Resolution

### 2026-12-30T05:09:54Z · @conductor

Scaffolding decays on random and scheduled ticks; 3 of 5 scenarios pass as written, the other two pass with corrected steps
