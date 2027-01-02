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

# thaumrust_3: spec part other3

## Description

Part mode for target/fleet/parts/thaumrust_3/other3.txt: outline planning/mods/thaumrust_3.parts/other3.md, attributes planning/mods/thaumrust_3.parts/other3.features.json, tickets planning/mods/thaumrust_3.tickets/other3.json. Scope: Thaumcraft 3 for 1.4.7 only (assets/decompiled/Thaumcraft).

## Comments

### 2026-12-27T23:02:15Z · @spec-writer

[spec-writer] partial: Part other3 outlined with 25 o3- tickets (2450k tokens); one order fault of mine and part of the registration counts are left.
Files: planning/mods/thaumrust_3.parts/other3.md, planning/mods/thaumrust_3.parts/other3.features.json, planning/mods/thaumrust_3.tickets/other3.json
STATUS partial. TICKETS 25, 2450k. CHECK=1: 35 problems, 1 mine (first item left), the others older (features and items without a contract pair before them).
LEFT, exactly: (1) o3-modules.after needs og-modules-sites (both edit glue/worldgen/mod.rs). (2) o3-modules' text asks it to declare client::aspect_icon in glue/client/mod.rs, which is not among its files: take that out and add glue/client/mod.rs to o3-aspect-icon's files, with the declaration in its text. (3) Compare registrations of blocks, items, entities and tile entities with the merged outline: not done. (4) Run CHECK=1 again.
COUNTS registered/outlined. Research entries 85/85 (Config:2160-2780: 18 auto-unlocked and unnamed, 67 in variables); research.xml 85 projects, 213 pages, one ticket. Arcane recipes 46: 39 blocks here, 7 items in it-recipes-arcane. Infusion: 78 by the registry, 18 blocks counted here, the item ones not recounted. Crafting: 20 blocks here; the registry says 39 in all, not recounted. Crucible 11 by the registry, not recounted. Smelting 5 plus 4 for other mods' metals; bonuses 6 plus 4. Packets 28 ids: 16 block entity state (engine), bore dig in be1, 3 aura in o2, 6 in o3 (41, 60, 61, 100, 101, 110), 2 deferred with the carpet (30, 40). Sounds 53 files, 26 events / same. Key bindings none, commands none (searched KeyBinding and registerCommand), achievements none (method is empty). Config and generators: o2 and og parts, not recounted. Blocks, items, entities, tile entities: NOT compared.
EXISTING TICKETS THAT MUST COME AFTER MINE: be2-research-table after o3-notes, o3-research-player, o3-derive-glue; it-research-items after o3-notes, o3-research-player; it-wand-service after o3-crucible-wand; be1-crucible-melt needs o3-derive-glue; be1-furnace after o3-smelting-bonus; be1-gui-research-map after o3-research-player, o3-book-texts; be1-gui-research-pages, -recipes and -structures after o3-book-model, o3-book-texts; be1-gui-research-table, o1-screen-aspects, o1-held-notes and the other aspect displays after o3-aspect-icon; o1-screen-aspects and it-tool-pickaxe after o3-derive-glue; o2-aura-sync, be1-bore-dig after o3-net; it-wand-build, it-wand-trade, it-tool-axe, ent-wisp after o3-net-effects; it-recipes-crucible after o3-smelting-bonus (metal check); every ticket that plays a sound after o3-sounds. o1-aspect-table waits for the function of o3-derive-glue but o3-derive is after o1-aspect-table: keep the function passed in, no cycle. be1-gui-popup is before o3-research-player.
NEEDED FROM o1: o1-research-model, o1-recipe-crucible, o1-recipe-load, o1-aspect-table, o1-aspects, o1-particles-a/b, o1-tex-aspects, o1-tex-particles.
HOOKS: native_net_*, attachments, recipe hooks (36), chunk_load, level tick, entity join. CORE: none looked up.
OPEN: which 1.4.7 classes vi and uo are (Tool aspect by durability); whether the host can place a feature in a loaded chunk (o3-regen). NOT CONFIRMED IN THE JAVA: ThaumcraftWorldGenerator (not opened here), Config:2913-3039 (read only to 2912 and from 3040), so tin's lines are seen, silver's are not, and lead's in part.

### 2026-12-27T23:05:51Z · @spec-writer

[spec-writer] done: Part other3 finished: every registered block, tile entity, item and entity is outlined, recipes recounted and all covered, four o3 tickets corrected; CHECK=1 left to the conductor.
Files: planning/mods/thaumrust_3.parts/other3.md, planning/mods/thaumrust_3.tickets/other3.json
STATUS: done. TICKETS: 25, 2450k (unchanged). HOOKS: level.place_feature (exists), native_net_*, attachments, recipe hooks, chunk_load, level tick. CORE: none. OPEN: 1 (classes vi and uo, below).
CHECK=1 not run, as ordered; the conductor must run it.
COUNTS, Java / outline. Block ids 24/24, with variants 100/100. Tile entities 24/24, all named in the blocks' java fields. Item ids 50/50, with variants 96/92: the 4 not among the items are ItemResource 1 (Nitor, block nitor), ItemArcaneDoor (block arcane_door), ItemNugget 0 and 1 (iron and copper nugget, vanilla's). Entities 18/18. Nothing is in the outline and not in the Java. Deferred there: flying_carpet (item, entity), rod_of_the_nine_hells. Names in the Java with nothing registered under them here: Protective Runes (4 armour names), entWizardId (config id; the villager is the feature wizard_villager). Enchantments 6, held by the o2-enchant tickets. warded_glass has a TileOwned: confirmed (BlockCosmeticOpaque:87).
RECIPES, Java / registry: crafting 41/39 (the 2 more are iron ingot to nuggets and back, vanilla's); arcane 46/46; infusion 78/78 (18 blocks, 60 items); crucible 11/11; smelting 5, plus 1 per found metal (4), plus 2 crafting per found metal (8, left to the metal's owner). Carpet and Nine Hells rod have no recipe. By the ranges as the linking agent has them now, no recipe of initRecipes or Config:609-613 is uncovered.
Config:2913-3039 read, and 3041-3075: tin, silver and lead are as copper; o3-smelting-bonus was right, line ranges added to its text. The rest of the range is aspects of other mods' ores, which o2-aspects-mods covers (2822-3086).
o3-regen: the engine CAN place a feature in a loaded chunk (horizon-mod-vocab/src/host/level_features.rs); how is in the ticket.
AFTER LINKS: og-modules-sites is already after o3-modules; do NOT add the reverse the first report asked for, it would be a cycle. o3-regen needs og-cinderpearl. The other links are in the first partial report on the bead.
Still open from before: which 1.4.7 classes vi and uo are (Tool aspect by durability).

## Resolution

### 2026-12-27T23:05:52Z · @conductor

Part other3 finished: every registered block, tile entity, item and entity is outlined, recipes recounted and all covered, four o3 tickets corrected; CHECK=1 left to the conductor.
