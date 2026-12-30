---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: icbm-3-code
labels:
- mod:icbm
- role:spec-writer
---

# rustbm: Test levels of 90 outline attributes, sulfur sharing

## Description

## Comments

### 2026-12-28T11:20:10Z · @spec-writer

[spec-writer] partial: rustbm outline levels: 110 L7 prefixes in parts set to L1-L6 (merged features too), sulfur/sulfur_ore marked shared_with rustyrails, radioactive_block outline and contract added. Contract-check outline problems 90 -> 42, duplicate 3 -> 1, contract 2 -> 1. 42 left are stale L7 in contract JSONs, fixed by the generators.
Files: planning/mods/icbm.parts/*.features.json (L7 -> L1..L6, 110 attributes; registry.features.json also shared_with and radioactive_block), planning/mods/icbm.features.json (same level and shared_with edits; spec-merge did not carry them), planning/mods/icbm.contract/radioactive_block.json (new), planning/mods/icbm.md (spec-merge output), target/fleet/progress/icbm-outline-cc.txt
Counts before/after (make contract-check MOD=rustbm): outline 90 -> 42; duplicate 3 -> 1; contract 2 -> 1; attribute 414 -> 401 (not diffed by text; no new attribute problem was checked by set). Levels: L1 30, L2 10, L3 49, L4 18, L6 2 (rules in scratchpad levels.py). 'all mods together' and config-ban attributes kept a level for the part one game can show (placement L1, grenade item L2, cart and blast L3); no finished mod has a convention for these (grep found none). Radioactive block: BlockRadioactive(id, 4, blocks.png), hardness 0.2, resistance 0.1, registered as 'Radioactive' only when no other mod has blockRadioactive (ZhuYao#init, 3 Java calls used). Its own behaviour (b(true) flag, random tick) not read. Sulfur duplicates: rustbm sulfur and sulfur_ore now carry shared_with rustyrails; rustbm:sulfur still flags minecraft:sulfur (vanilla) as a duplicate. Port files that would change for the sulfur/minecraft decision: content/data/icbm/recipe/{flammable_spikes,gunpowder_charcoal,gunpowder_coal,incendiary_explosives,sulfur_smelt}.json; content/data/icbm/loot_table/blocks/sulfur_ore.json; content/data/c/tags/{block/ores,item/ores,item/dusts}/sulfur.json; content/data/icbm/worldgen/{feature,placed_feature}/ore_sulfur.json; content/data/minecraft/tags/block/{mineable/pickaxe,needs_stone_tool}.json; content/assets/icbm/{items/sulfur,items/sulfur_ore,blockstates/sulfur_ore,models/item/sulfur,models/block/sulfur_ore,lang/en_us}.json; content/data/icbm/horizon/creative_tab/icbm.json; asset-map.json; generators gen_base.py, gen_carriers.py, gen_contracts_contraption.py; tests/e2e_actions.json. Not changed. Still unsettled: 'not read' attributes (126 in merged file), not sampled beyond BlockRadioactive.
