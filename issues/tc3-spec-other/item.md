---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3
labels:
- step:1
- mod:thaumrust_3
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: spec part other

## Description

Part mode for target/fleet/parts/thaumrust_3/other.txt: outline planning/mods/thaumrust_3.parts/other.md, attributes planning/mods/thaumrust_3.parts/other.features.json, tickets planning/mods/thaumrust_3.tickets/other.json. Scope: Thaumcraft 3 for 1.4.7 only (assets/decompiled/Thaumcraft).

## Comments

### 2026-12-27T22:57:18Z · @spec-writer

[spec-writer] done: Part other written: aspects, recipe matching, research entries, HUDs, held items, particles; 29 tickets, clean in tickets-check.
Files: planning/mods/thaumrust_3.parts/other.md, planning/mods/thaumrust_3.parts/other.features.json, planning/mods/thaumrust_3.tickets/other.json
STATUS: done
SPEC: planning/mods/thaumrust_3.parts/other.md
TICKETS: 29 tickets, 2580k tokens. Keys depended on in other parts: it-tex-core, bl-tex-ores, bl-tex-plants, it-content-armour, it-content-robes, it-research-items, it-wand-vis, it-wand-trade, it-wand-render, o2-test-misc-a, o2-test-misc-b.
HOOKS: GUI layers, screen_render_post, particle providers, client tick, custom recipe types; drawing an item in the first-person hand is not confirmed for the engine.
CORE: none new. OPEN: 5 (follow_ups).
COUNTS (registered, outlined), my files only: aspects 48+unknown, 49; recipe classes 6, 6; entity renderers 12, 12 (entities part; the carpet's is deferred); block entity renderers 16, 16 (block entity parts); block renderers 14, 14 by the parts' titles (not compared one by one); item renderers 3, 3 (jar in items); animated sprites 6, 6; tick handlers 3, 3 (GUITicker here; AuraWorldTicker and WorldTicker in other2/other3); HUDs 4, 3 plus the rod's charge row deferred. Not counted, not in my files: blocks, items, entities, tile entities, recipes, generators, packets, keys, commands, config, GUI ids. Multiblocks: none defined in my files; none found that no part covers.
FLUX GOO: no class places the first BlockFluxGoo. It is written only by EntityFallingFluxGoo:73 and :106, and that entity is made only by BlockFluxGoo:153 (text search for blockFluxGoo and new EntityFallingFluxGoo; an indirect placement by numeric id was not searched for).
MUST COME AFTER MINE: it-recipes-arcane, -infusion ones (-golems, -golem-parts, -wands, -gear, -infusion-misc), -crucible after o1-recipe-load; be1-worktable, be1-gui-infusion, be2-altar-sources, be2-altar-craft, be1-crucible-melt after o1-recipe-load; be1-crucible-heat, be1-alembic, be1-warded-jar, it-phials, ent-wisp after o1-aspects; be2-research-table, be2-research-bonus, be1-gui-research-*, be1-gui-popup, it-research-items after o1-research-model; be1-render-bore after o1-particles-bore; be1-render-jars, be1-crucible-heat after o1-particles-b; o2-research-a..d after o1-research-model. Chosen from titles; their `after` lists were not read.
DEFERRED: Flying Carpet and Rod of the Nine Hells; no o1 ticket builds for them.
CHECK: tickets-check has no line about other.json; 49 remain in other parts.
NOT CONFIRMED: obfuscated item ids of Config#initTags; formulas of the three computed animations; which items use core#177 and world#18; FXBeam*, FXLightningBolt*, FXScorch and TCFontRenderer were read by outline only.

## Resolution

### 2026-12-27T22:57:18Z · @conductor

Part other written: aspects, recipe matching, research entries, HUDs, held items, particles; 29 tickets, clean in tickets-check.
