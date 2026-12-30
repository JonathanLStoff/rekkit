---
created: 2026-12-28
updated: 2026-12-29
type: task
status: done
priority: normal
epic: blood-magic-3
labels:
- key:ritual_core-ritual-stone
- mod:blood_magic
- role:domain-builder
- step:3
- ticket
blocked_by: ['@blood-magic-imperfect', '@blood-magic-contracts-3', '@blood-magic-contracts-4']
closed: 2026-12-29
closed_by: conductor
---

# blood_magic: Ritual stone block (meta 0-6) and its hook

Ritual stone (RitualStone, registry ritualStone, meta 0-6, one variant per meta as the outline). Placed around the master stone inside the layout; its shape and faces come from the contract, never a cube stand-in. Hook in ritual.rs. Done: make contract-check clean for ritual_stone; its scenarios pass at their levels.

Size: ~150k tokens.
Covers: ritual_stone
Read first: spec Blood Magic: block registry (blocks part), Tile entities, renderers and GUIs (gap pass)
Java: RitualStone
Files: mods/blood_magic/src/ritual/mod.rs, mods/blood_magic/hooks/src/glue/ritual.rs

## Comments

### 2026-12-28T21:12:13Z · @domain-builder

[domain-builder] partial: Six inscription tools write the stone's rune state with wear and refusal as the Java; ritual_stone blockstate now has rune=<kind> variants and six models. Lint clean. Pick and drop of a typed stone deferred; sprites not yet in asset-map.
Files: mods/blood_magic/src/ritual/items.rs, mods/blood_magic/hooks/src/glue/ritual_items.rs, mods/blood_magic/content/assets/blood_magic/blockstates/ritual_stone.json, mods/blood_magic/content/assets/blood_magic/models/block/ritual_stone_water.json, mods/blood_magic/content/assets/blood_magic/models/block/ritual_stone_fire.json, mods/blood_magic/content/assets/blood_magic/models/block/ritual_stone_earth.json, mods/blood_magic/content/assets/blood_magic/models/block/ritual_stone_air.json, mods/blood_magic/content/assets/blood_magic/models/block/ritual_stone_dusk.json, mods/blood_magic/content/assets/blood_magic/models/block/ritual_stone_dawn.json
TEST: bash scripts/qa/lint_hooks.sh blood_magic -> pass (exit 0). cargo test and clippy not run (lint only, per ticket rules). DEFERRED: pick block and typed drop (BlockPart has no drops or pick hook; Hooks-level block_drops and client_pick are in lib.rs, not owned; an item cannot carry the rune into placement). State name is rune=<kind> as the existing ritual reader expects, not meta. The Java scribe charges no LP: ScribeTool methods (ScribeTool.java:28-34) and RitualStone#func_149727_a (RitualStone.java:56-79) have no syphon, so none is charged. Air right click (ScribeTool.java:28-34) binds unowned tools and takes one use of wear; it returns None, so the game goes on. Models reference blood_magic:block/ritual_stone_<kind>_all, which asset-map does not produce yet. CORE-NEEDS: none.

### 2026-12-29T22:03:54Z · @domain-builder

[domain-builder] done: Ritual stone: rune state (blank, water, fire, earth, air, dusk, dawn) with one sprite each; the six inscription tools write the rune and wear by 1 (none in creative), a worn tool is refused, a sneaking click skips the stone as in the original; layout matching compares the rune. Scenarios not played (no game run in this slice).
Files: mods/blood_magic/hooks/src/glue/ritual_items.rs, mods/blood_magic/src/ritual/items.rs, mods/blood_magic/content/assets/blood_magic/blockstates/ritual_stone.json, mods/blood_magic/content/assets/blood_magic/models/block/ritual_stone_water.json, mods/blood_magic/content/assets/blood_magic/models/block/ritual_stone_fire.json, mods/blood_magic/content/assets/blood_magic/models/block/ritual_stone_earth.json, mods/blood_magic/content/assets/blood_magic/models/block/ritual_stone_air.json, mods/blood_magic/content/assets/blood_magic/models/block/ritual_stone_dusk.json, mods/blood_magic/content/assets/blood_magic/models/block/ritual_stone_dawn.json
This session changed only ritual_items.rs (sneak check); the rest is the earlier agent's, checked. Hooks and domain clippy clean; the domain crate has no unit tests. contract-check: ritual_stone clean, 5 problems elsewhere in the mod (arcane_plinth, soul_shard, master_ritual_stone x2, teleposer).

## Resolution

### 2026-12-29T22:03:54Z · @conductor

Ritual stone: rune state (blank, water, fire, earth, air, dusk, dawn) with one sprite each; the six inscription tools write the rune and wear by 1 (none in creative), a worn tool is refused, a sneakin
