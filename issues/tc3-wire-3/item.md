---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3
labels:
- step:3
- mod:thaumrust_3
- role:hook-engineer
- ticket
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: wiring left over: infused stone effects, carved totems, metal gate, tab items

Read planning/mods/thaumrust_3.engine/blocks.md and world.md. The logic exists in mods/thaumrust_3/src; connect it in mods/thaumrust_3/hooks/src. Do these:
- infused stone xp, aura ticks and hit sparkles in glue/blocks/infused_stone.rs (thaumcraft-3-infused-6)
- Infused stone hit sparkles fall with gravity 0.2, the original has 0.1 (infused-stone-hit)
- world generation must place obsidian totems with their carved state (thaumcraft-3-world-7)
- gate TRANSTIN, TRANSSILVER and TRANSLEAD research and their crucible recipes on glue::smelting_bonus::metal_found (thaumcraft-3-gate)
- show the tin, silver and lead native clusters in the creative tab when their metal is present (thaumcraft-3-show-2)
- a summoned firebat must drop nothing (native code) (thaumcraft-3-summoned-2)
- the alembic and magic mirror miss /setblock and /fill, which skip pre_remove_side_effects (thaumcraft-3-alembic)
Detail of each: issues/<name>/item.md. Some may be done already: check first.
Done: each line is true or reported as an engine gap; `cargo test --locked` passes in hooks/ and `make check-mods MOD=thaumrust_3` passes.

## Comments

### 2026-12-28T18:54:20Z · @hook-engineer

[hook-engineer] done: Two lines needed code: infused stone hit sparkles now fall with gravity 0.1, and alembics and mirrors removed by /setblock or /fill now spill, drop and unlink. The other five lines were already wired (checked by reading). Nothing was played in the game.
Files: mods/thaumrust_3/hooks/src/glue/blocks/removed.rs, mods/thaumrust_3/hooks/src/glue/blocks/mod.rs, mods/thaumrust_3/hooks/src/glue/blocks/alembic.rs, mods/thaumrust_3/hooks/src/glue/blocks/magic_mirror.rs, mods/thaumrust_3/hooks/src/glue/blocks/infused_stone.rs, mods/thaumrust_3/hooks/src/glue/client/particle_light.rs, mods/thaumrust_3/hooks/src/lib.rs
STATUS: done
HOOKS:
- block_changed_by -> alembic::changed, magic_mirror::changed -> note what went in removed.rs (Removed<T>). The level tick leaves out the places pre_remove_side_effects already queued (so '/setblock .. destroy' and a player's break count once) and spills, drops and unlinks the rest. The note is in memory only: what a command removed is lost if the server stops before the next level tick; ordinary breaks are still saved.
- add_hit_effects -> infused_stone -> particle_light::infused_stone_sparkle, gravity 0.1 (UtilsFX#infusedStoneSparkle:67); block_sparkle keeps 0.2.
ALREADY WIRED, found by reading, not changed:
- infused stone xp (block_drops), aura trades (random_tick, then level_tick_post) and sparkles.
- totems: worldgen/nodes.rs and worldgen/hilltop.rs place Look::of(..).state().
- metals: research::list filters by metal_found; the three crucible recipes are gated by data conditions on c:ingots/<metal>, the same tag, and also on c:nuggets/<metal>, not by a call to metal_found.
- creative tab: the JSON lists the tin, silver and lead clusters and smelting_bonus::creative_tab removes those whose metal is missing.
- firebat::drops (living_drops) clears a summoned one's drops.
GAPS: none in horizon.
NOT PLAYED: no game or contract scenario was run. A plain setblock over a mirror now drops a mirror item, which scenarios that reuse a place may see.
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass; cargo test --locked in hooks/ 506 passed.

## Resolution

### 2026-12-28T18:54:20Z · @conductor

Two lines needed code: infused stone hit sparkles now fall with gravity 0.1, and alembics and mirrors removed by /setblock or /fill now spill, drop and unlink. The other five lines were already wired
