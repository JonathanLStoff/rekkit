---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: nether-ores-3-2
labels:
- key:blocks2-content
- mod:rusty_nether_ores
- role:content-author
- step:3
- ticket
blocked_by: ['@nether-ores-contracts', '@nether-ores-contracts-8', '@nether-ores-contracts-2', '@nether-ores-contracts-9', '@nether-ores-contracts-3', '@nether-ores-contracts-10', '@nether-ores-contracts-4', '@nether-ores-contracts-11', '@nether-ores-contracts-5', '@nether-ores-contracts-12', '@nether-ores-contracts-6', '@nether-ores-contracts-13', '@nether-ores-32']
closed: 2026-12-27
closed_by: conductor
---

# rusty_nether_ores: Block data, loot, tags, names and creative tab of all 33 blocks

Run make content-gen for the 33 blocks, then write what it leaves: block data (ores hardness 5, resistance 0.6; hellfish_netherrack 0.4 and 0.4; stone sounds; the ores need an iron pickaxe). Loot: coal (D 2), diamond (2), lapis (16), redstone (6) and emerald (2) get the 11-entry table of 'Drop formula as data'; the other 27 ores drop themselves; hellfish_netherrack drops nothing. Tags: minecraft:mineable/pickaxe (all 33), minecraft:needs_iron_tool (the ores), minecraft:infiniburn_overworld (all 33 and #rusty_nether_ores:acts_as_nether_ore), c:ores/nether_<name> for each ore and never c:ores/<name>, and rusty_nether_ores:acts_as_nether_ore with minecraft:nether_quartz_ore. Names from the registry (Ferrous and Pig Iron are the original's; hellfish_netherrack is Netherrack). Creative tab Nether Ores: the 32 ores in order, icon nether_diamond_ore, no hellfish block. Many near-equal files: write them with a throwaway script in target/. Done: check-mods passes and contract-check is clean for the 33 blocks; the L1 and L2 scenarios pass, except the experience ones (blocks2-drops).

Size: ~130k tokens.
Covers: nether_coal_ore, nether_diamond_ore, nether_gold_ore, nether_iron_ore, nether_lapis_ore, nether_redstone_ore, nether_copper_ore, nether_tin_ore, nether_emerald_ore, nether_silver_ore, nether_lead_ore, nether_uranium_ore, nether_nikolite_ore, nether_ruby_ore, nether_peridot_ore, nether_sapphire_ore, nether_platinum_ore, nether_nickel_ore, nether_steel_ore, nether_iridium_ore, nether_osmium_ore, nether_sulfur_ore, nether_titanium_ore, nether_mithril_ore, nether_adamantium_ore, nether_rutile_ore, nether_tungsten_ore, nether_amber_ore, nether_tennantite_ore, nether_salt_ore, nether_saltpeter_ore, nether_magnesium_ore, hellfish_netherrack, endless_fire, creative_tab
Read first: spec 3.1 The ores, 3.2 Hellfish netherrack, 4. Complete registry, 2.8 Creative tab, Drop formula as data, Endless fire, Ore block items
Files: mods/rusty_nether_ores/content/data/rusty_nether_ores/horizon/block, mods/rusty_nether_ores/content/data/rusty_nether_ores/loot_table/blocks, mods/rusty_nether_ores/content/data/rusty_nether_ores/tags/block/acts_as_nether_ore.json, mods/rusty_nether_ores/content/data/minecraft/tags/block, mods/rusty_nether_ores/content/data/c/tags/block/ores, mods/rusty_nether_ores/content/assets/rusty_nether_ores/blockstates

## Comments

### 2026-12-27T23:10:41Z · @content-author

[content-author] partial: All content for the 33 blocks is written and check-mods passes; contract-check still lists 192 problems, all from one wrong key in mods/rusty_nether_ores/asset-map.json, which this role does not own.
Files: mods/rusty_nether_ores/content/data/rusty_nether_ores/horizon/block/*.json, mods/rusty_nether_ores/content/data/rusty_nether_ores/horizon/creative_tab/*.json, mods/rusty_nether_ores/content/data/rusty_nether_ores/loot_table/blocks/*.json, mods/rusty_nether_ores/content/data/rusty_nether_ores/tags/block/acts_as_nether_ore.json, mods/rusty_nether_ores/content/data/minecraft/tags/block/{mineable/pickaxe,needs_iron_tool,infiniburn_overworld}.json, mods/rusty_nether_ores/content/data/c/tags/{block,item}/ores/nether_*.json, mods/rusty_nether_ores/content/assets/rusty_nether_ores/{blockstates,models,items,lang}/**
COUNTS: 33 blocks, 33 block items, 0 recipes, 33 loot tables, 34 lang keys. CHECK: make check-mods MOD=rusty_nether_ores pass; make contract-check MOD=rusty_nether_ores FAIL (192 = 32 ores x 6 faces, 'no netherores/textures/blocks/<Name>.png in the archives of asset-map.json'). In a scratch copy, changing only source_jar to source_archives gave 'rusty_nether_ores matches its contract'. That run also warned that no prepared Minecraft resources are on this machine, so the comparison with vanilla's items and blocks was skipped. NOT RUN: the L1, L2 and L4 scenarios in game. Template minecraft:stone for all 33. content-gen's models named textures <name>_all; changed to the existing <name>.png. c:ores/nether_<name> written as block and item tags (the ticket's file list named only the block ones). Fortune tables have the ticket's 11 entries: Silk Touch first, then 10 by Fortune level. MISSING: nothing.
