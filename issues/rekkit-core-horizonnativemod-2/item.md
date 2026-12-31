---
created: 2026-11-12
updated: 2026-12-30
type: feature
status: done
priority: normal
labels:
- core
- for:rustpower_2
- mod
- mod:rekkit_core
- path:crates/rekkit_core
- tier:Hard
- wave:core
beads_id: rk-p2g.10
epic: rekkit-core-3
closed: 2026-12-30
closed_by: conductor
---


# rekkit_core: HorizonNativeMod hooks native_random_tick, native_chunk_load/worldgen, native_hurt_enemy, native_place_block

The trait has none of these; the engine has native_random_tick (GameLevel), native_hurt_enemy (Game) and chunk load hooks, and the mixin helpers in native/mixins/rustpower_2/*.rs (not under src/) are stubs. Core must expose the hooks, then lib.rs calls rustpower_2::world_hooks::{flora_random_tick,chunk_features,melee_damage,ribbon_placement}.

## Beads import

- Beads id: `rk-p2g.10`
- Beads status: `open`
- Beads priority: `2`
- Beads type: `feature`
- Created (Beads): 2026-11-03T03:50:12Z

## Resolution

### 2026-12-30T08:21:05Z · @conductor

Moot (12-30): filed 11-12 for rustpower_2 against the old native/mixins layout. rustpower_2 has since been finished, renamed and released on the hooks/ crate without this shared-crate piece. Reopen with the failing scenario if a play shows the behaviour missing.
