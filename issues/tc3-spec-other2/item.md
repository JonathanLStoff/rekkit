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

# thaumrust_3: spec part other2

## Description

Part mode for target/fleet/parts/thaumrust_3/other2.txt: outline planning/mods/thaumrust_3.parts/other2.md, attributes planning/mods/thaumrust_3.parts/other2.features.json, tickets planning/mods/thaumrust_3.tickets/other2.json. Scope: Thaumcraft 3 for 1.4.7 only (assets/decompiled/Thaumcraft).

## Comments

### 2026-12-27T22:56:20Z · @spec-writer

[spec-writer] done: Part other2 outlined: aura engine and regeneration, flux events, node drawing, enchantments, config, chest loot, object aspect and research tables; 25 tickets, 2730k tokens.
Files: planning/mods/thaumrust_3.parts/other2.md, planning/mods/thaumrust_3.parts/other2.features.json, planning/mods/thaumrust_3.tickets/other2.json
STATUS: done
SPEC: planning/mods/thaumrust_3.parts/other2.md
TICKETS: 25 tickets, 2730k tokens. The check has no problem in other2; it still fails on other parts (below).
DEFERRED: Flying Carpet and Rod of the Nine Hells have no ticket here; noted as deferred.
AURA: no regeneration in AuraManager, AuraCalculationThread, AuraUpdateThread or AuraWorldTicker; only neighbours and TileCrystal raise a node. +1 per 1200 ticks to base, from 0 too (AURA_REGEN_TICKS).
COUNTS (registered in this part's files, outlined): enchantments 6/6 (new). Config options 24 non-id options read, 22 kept, backup_interval and backup_files dropped. Tick handlers 2 in registerTickers: AuraWorldTicker here, WorldTicker in items/other3. Block registrations 24 calls and tile entities 24 calls in CommonProxy#registerBlocks: each has a ticket in the blocks parts, compared by ticket title and covers only (24/24 and 24/24). Biome aura registrations: og-biome-info, NOT compared. Research entries about 85 'new ResearchItem' hits (one may not be an entry), covered by line range, not outlined one by one. Loot items 7/7. Object aspect entries: covered by line range, not counted. Mob spawns 2 (Angry Zombie 6, Firebat 10): covered by ent-mob-drops-spawns. Aura packets sent 3/3 (node, transfer, deletion). Commands: java-find for 'Command' gave only an aspect's text, so none found. Key bindings: 'KeyBinding' gave no hit, but the names are obfuscated: not confirmed. Golem AI goals: 18 files in the list, all left to ent-*, by ticket title only. Tile models: 12, left to be1-/be2-render, by title only.
MUST COME AFTER MINE: o2-aura-glue before og-queue, og-nodes, og-silverwood, og-hilltop, og-mound, bl-saplings, bl-infused, be1-clusters, be1-capacitor, be1-core, be1-crucible-melt, be1-alembic, be1-furnace, be1-bore-state, be1-bore-dig, be2-levitator, be2-mirror-transport, ent-golem-core, it-gear-repair, it-gear-boots, the it-tool-* and it-wand-* that spend or fill vis. o2-aura-node before og-node-rules. o2-config before og-node-rules, og-ores-*, bl-warded-*, be1-plate, be2-door, be2-owned, be2-research-table, ent-mob-drops-spawns, the ent-golem-* that open chests, it-portable-hole, it-research-items. o2-enchant-files before it-wand-basic, it-wand-trade, it-wand-excavation, be1-bore-state, it-gear-repair. o2-research-d before be1-gui-research-map. This list is from titles and callers, not from the tickets' text.
NEEDED FROM other: the aspect enum (EnumTag) and AuraNode's type enum before o2-aura-node and o2-aspects-a; the client node store (AuraManagerClient) before o2-aura-sync; the goggles and thaumometer HUD (GUITicker). NEEDED FROM other3: the research entry type and the .contract/.contract_b pair for research before o2-research-a; packet channel (PacketHandler); networking coverage; chunk-by-chunk regeneration with regen_key (EventHandler, ThaumcraftWorldGenerator); recipe-derived aspects (ThaumcraftCraftingManager). My tickets do not name those keys because the parts were not written yet.
OPEN: 3: the three follow_ups marked decide or check.
NOT READ: Config#initTags, #initResearch and #initModCompatibility beyond samples; UtilsFX bodies; the models and AI classes; updateNodeNeighbours.
HOOKS: level tick, attachments, net, config dir, spawn mob, render_level_stage/pipeline_quads. CORE: none.

### 2026-12-27T22:58:47Z · @spec-writer

[spec-writer] done: CORRECTED report (the first one was filed before a last change): part other2 has 23 tickets, 2490k tokens.
Files: planning/mods/thaumrust_3.parts/other2.md, planning/mods/thaumrust_3.parts/other2.features.json, planning/mods/thaumrust_3.tickets/other2.json
STATUS: done
SPEC: planning/mods/thaumrust_3.parts/other2.md
TICKETS: 23 tickets, 2490k tokens (the first report said 25: Config#initTags is ticketed by part other). They depend on o1-modules, o1-aspects, o1-aspect-data-a/b/c, o1-client-nodes, o1-research-model, o1-contract-research-a/b, and on it-content-*, it-tex-*, it-gear-goggles, ent-wisp, ent-zombies, ent-firebat. The check has no problem in other2; it still fails on other parts (below).
DEFERRED: Flying Carpet and Rod of the Nine Hells have no ticket here; noted as deferred.
AURA: no regeneration in AuraManager, AuraCalculationThread, AuraUpdateThread or AuraWorldTicker; only neighbours and TileCrystal raise a node. +1 per 1200 ticks to base, from 0 too (AURA_REGEN_TICKS).
COUNTS (registered in this part's files, outlined): enchantments 6/6 (new). Config options 24 non-id options read, 22 kept, backup_interval and backup_files dropped. Tick handlers 2 in registerTickers: AuraWorldTicker here, WorldTicker in items/other3. Block registrations 24 calls and tile entities 24 calls in CommonProxy#registerBlocks: each has a ticket in the blocks parts, compared by ticket title and covers only (24/24 and 24/24). Biome aura registrations: og-biome-info, NOT compared. Research entries about 85 'new ResearchItem' hits (one may not be an entry), covered by line range, not outlined one by one. Loot items 7/7. Object aspects: Config#initTags is in o1-aspect-data-*, Config#initModCompatibility in o2-aspects-mods by line range; entries not counted. Mob spawns 2 (Angry Zombie 6, Firebat 10): covered by ent-mob-drops-spawns. Aura packets sent 3/3 (node, transfer, deletion). Commands: java-find for 'Command' gave only an aspect's text, so none found. Key bindings: 'KeyBinding' gave no hit, but the names are obfuscated: not confirmed. Golem AI goals: 18 files in the list, all left to ent-*, by ticket title only. Tile models: 12, left to be1-/be2-render, by title only.
MUST COME AFTER MINE: o2-aura-glue before og-queue, og-nodes, og-silverwood, og-hilltop, og-mound, bl-saplings, bl-infused, be1-clusters, be1-capacitor, be1-core, be1-crucible-melt, be1-alembic, be1-furnace, be1-bore-state, be1-bore-dig, be2-levitator, be2-mirror-transport, ent-golem-core, it-gear-repair, it-gear-boots, the it-tool-* and it-wand-* that spend or fill vis. o2-aura-node before og-node-rules. o2-config before og-node-rules, og-ores-*, bl-warded-*, be1-plate, be2-door, be2-owned, be2-research-table, ent-mob-drops-spawns, the ent-golem-* that open chests, it-portable-hole, it-research-items. o2-enchant-files before it-wand-basic, it-wand-trade, it-wand-excavation, be1-bore-state, it-gear-repair. o2-research-d before be1-gui-research-map. This list is from titles and callers, not from the tickets' text.
other: finished; my tickets follow its keys. o1-hud-goggles and o1-node-sparks must come after o2-aura-sync. NEEDED FROM other3: packet channel (PacketHandler); networking coverage; chunk-by-chunk regeneration with regen_key (EventHandler, ThaumcraftWorldGenerator); recipe-derived aspects (ThaumcraftCraftingManager). My tickets do not name those keys of other3 because it was not written yet.
OPEN: 3: the three follow_ups marked decide or check.
NOT READ: Config#initTags, #initResearch and #initModCompatibility beyond samples; UtilsFX bodies; the models and AI classes; updateNodeNeighbours.
HOOKS: level tick, attachments, net, config dir, spawn mob, render_level_stage/pipeline_quads. CORE: none.
FOLLOW-UPS: the others are in the first report, already filed; only the changed one is repeated here.

### 2026-12-27T22:58:47Z · @conductor

Report filed, status not changed to done: issuectl close tc3-spec-other2: Error: validation: issue tc3-spec-other2 already has a closing status (done); use `update` to change status. Redo this work when the issue is ready (make fleet-ready).

## Resolution

### 2026-12-27T22:56:20Z · @conductor

Part other2 outlined: aura engine and regeneration, flux events, node drawing, enchantments, config, chest loot, object aspect and research tables; 25 tickets, 2730k tokens.
