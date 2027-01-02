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

# thaumrust_3: plant soil, flight bonus, infused stone tint, crucible surface

Open ends the other tickets left; each one's detail is in issues/<name>/item.md. Some may be done already: check first, with one search each.
- Flowers: soil and light rules in Rust (flowers-soil-light)
- Research table: Flight bonus counts everything off the ground, the original only what just jumped or was knocked (research-table-flight)
- tint the infused stones' overlay in the world (src/block_tints.rs FIXED) (thaumcraft-3-tint)
- draw the crucible's fluid surface (thaumcraft-3-draw-9)
- arcane levitator's top and bottom should not count as solid sides (thaumcraft-3-arcane-43)
The original's Java decides what is right.
Done: every line is true or answered in your report; cargo test --locked passes in both crates; `make check-mods MOD=thaumrust_3` passes.

## Comments

### 2026-12-28T18:23:10Z · @hook-engineer

[hook-engineer] done: Infused stones are tinted in the world, Flight counts only what just jumped or was knocked, the levitator's top and bottom hold nothing up; flower soil/light and the crucible's surface were already done. Tests and checks pass; nothing was looked at in the running game.
Files: mods/thaumrust_3/src/block_tints.rs, mods/thaumrust_3/hooks/src/glue/blocks/research_table_bonus.rs, mods/thaumrust_3/hooks/src/lib.rs, mods/thaumrust_3/content/data/thaumrust_3/horizon/block/arcane_levitator.json
HOOKS: living_jump, player_jump, living_knockback -> research_table_bonus::left_the_ground -> marks the entity airborne; level_tick_post (server) -> research_table_bonus::tick -> clears the marks of that level, as the original's entity tracker does after the block entities; server_stopped clears all. These three listeners take every entity, not only thaumrust_3 ones, because the bonus is about any living thing; they only record an id and never cancel.

EACH LINE: (1) flowers-soil-light: already in magical_flowers.rs (own soil list, light and sky via tc::magical_flowers::stays, on random tick and neighbour change); read, not changed. (2) research-table-flight: done as above. That field `am` is isAirBorne, and when the tracker clears it, is from knowledge of 1.4.7, not from decompiled Minecraft; TileResearchTable:246 only shows the obfuscated name. (3) thaumcraft-3-tint: six infused stones added to FIXED; the existing test compares them with the item models. (4) thaumcraft-3-draw-9: already drawn by CrucibleLook in render_essentia.rs; read, not changed. (5) thaumcraft-3-arcane-43: BlockLifter:50-52. Horizon works a block's sturdy faces out from collision_shapes (block_rules.rs patch_sturdy_faces), so the levitator got one: full sides, a rim 1/16 wide at full height, and the middle 0.001 lower at top and bottom. By the rules in block_support.rs that gives no full, centre or rigid support above or below and full support on the four sides. This is reasoned from the code: no test or game run confirms a torch is refused. The outline shape stays a full cube.

The JSON is outside my usual paths; I edited it because the ticket's item can only be fixed there.

GAPS: see follow_ups.
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass; cargo test --locked pass in both crates (hooks 485, main 1011 unit tests).

## Resolution

### 2026-12-28T18:23:11Z · @conductor

Infused stones are tinted in the world, Flight counts only what just jumped or was knocked, the levitator's top and bottom hold nothing up; flower soil/light and the crucible's surface were already do
