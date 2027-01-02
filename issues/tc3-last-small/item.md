---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: high
epic: thaumcraft-3
labels:
- step:4
- mod:thaumrust_3
- role:hook-engineer
- ticket
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: four small leftovers: a burning magic item, lists in regions, stale comments, a spare texture

# thaumrust_3: four small leftovers: a burning magic item, lists in regions, stale comments, a spare texture

Four small points; none changes what already passes in the game.

1. **A magic item goes on burning after it leaves the fire** (issue thaumcraft-3-magic-20). `hooks/src/glue/entities/special_items.rs`, `burns()`: it takes damage only while the middle of the item is in fire or lava. In the original the entity stays alight as any entity does. Read `EntitySpecialItem` for what it does itself (`make java-outline`/`java-show`), then let it stay alight for as long as the engine or vanilla keeps an item entity alight, and be put out by water.
2. **Lists that lose entries in regions** (thaumcraft-3-check-46). `lib.rs` calls the ticks of `entities/golems/lid.rs`, `items/tools.rs` and `items/world_wands.rs` in `level_tick_post`, which also runs once for each region of a split level. Check that an entry of one region is not dropped, or handled twice, by another region's tick. `glue/held.rs` (`held::take`) already does this for the saplings: use it where a list needs it. If a list is right as it is, say why in the report.
3. **Stale comments** (thaumcraft-3-comments): `client/glow.rs`, `client/node_sparks.rs`, `blocks/render_crystals.rs`, `blocks/render_starfield.rs` say the runes shader is only the sprite times the colour. It also drops texels of alpha 0.1 or less.
4. **A spare texture** (thaumcraft-3-textures-29): `textures/particle/vortex.png` looks like an unused copy of `block/vortex.png`. If nothing names it, remove it and its entry in `asset-map.json`.

Unit tests for points 1 and 2.

Acceptance: `make agent-gate MOD=thaumrust_3` and `make check-mods MOD=thaumrust_3` pass; the report says for each point what was done.

owns: mods/thaumrust_3/hooks/src/glue/entities/special_items.rs, mods/thaumrust_3/hooks/src/glue/entities/golems/lid.rs, mods/thaumrust_3/hooks/src/glue/items/tools.rs, mods/thaumrust_3/hooks/src/glue/items/world_wands.rs, mods/thaumrust_3/hooks/src/glue/held.rs, mods/thaumrust_3/hooks/src/glue/client/glow.rs, mods/thaumrust_3/hooks/src/glue/client/node_sparks.rs, mods/thaumrust_3/hooks/src/glue/blocks/render_crystals.rs, mods/thaumrust_3/hooks/src/glue/blocks/render_starfield.rs, mods/thaumrust_3/src/, mods/thaumrust_3/content/assets/thaumrust_3/textures/particle/vortex.png, mods/thaumrust_3/asset-map.json

## Comments

### 2026-12-29T05:24:41Z · @hook-engineer

[hook-engineer] done: Most of the four points was already in the tree when I started; I checked each one and added the missing part of point 1: rain also puts a burning magic item out.
Files: mods/thaumrust_3/hooks/src/glue/entities/special_items.rs
STATUS: done
POINT 1: burning on (Held::alight, saved as Fire; 8 s after fire, 15 s after lava, 1 damage a second, water puts it out) was already there with a test. EntitySpecialItem.java:49-50 calls super, so the usual Entity fire rules hold (those rules are from my knowledge of 1.4.7, the vanilla source is not in assets/decompiled). Added by me: rain (LevelRef::is_raining_at at the item's middle) puts it out too, and fire does not light an item that is wet; the unit test covers both.
POINT 2: no change made, the code already does it, with unit tests. lid.rs LEFT_OPEN uses held::take. lid.rs OPEN is not drained by the tick; it is keyed by golem, level and position. tools.rs WAITING takes only sweeps of players this part holds (held::holds_player), others are dropped after 5 s. tools.rs SPARED has one entry per player and is not touched by the tick. world_wands.rs QUEUES is split by loaded position under one lock and put back; it is keyed by dimension and does not need held::take. A swap waits up to 10 s for a player in another part. held.rs is at glue/blocks/held.rs, not glue/held.rs as the ticket says.
POINT 3: no change made. All four comments already say that texels of alpha 0.1 or less are dropped, which matches runes.wgsl line 5.
POINT 4: no change made. textures/particle/vortex.png does not exist and asset-map.json has only the block/vortex.png entry, which is used.
HOOKS: entity_tick_pre -> special_items::tick -> burning, water and rain
GAPS: none
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass; cargo test of the four files 34 passed. Rain was not tried in the running game.

## Resolution

### 2026-12-29T05:24:41Z · @conductor

Most of the four points was already in the tree when I started; I checked each one and added the missing part of point 1: rain also puts a burning magic item out.
