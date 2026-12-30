---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: nether-ores-3-2
labels:
- key:blocks2-drops
- mod:rusty_nether_ores
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@nether-ores-block-34', '@nether-ores-hook', '@nether-ores-contracts-17', '@nether-ores-contracts-18']
closed: 2026-12-27
closed_by: conductor
---

# rusty_nether_ores: Experience, drops that need another mod's item, and furnace recipes

drops.rs, for blocks in rusty_nether_ores: only. One table of the 16 ores with a drop item: candidate item ids in order, D, X; saltpeter's second candidate is thermal_rustpansion:niter_dust. lib.rs already hands block_drops to this module; attach exp_drop in drops::register. block_drops: for the 11 ores whose material is another mod's, when a candidate item is registered and the tool has no Silk Touch, replace the block in `drops` with that item, the count from the formula and the tool's Fortune level, drawn from the level's random. An explosion comes with no tool: keep each item with a chance of 1 / power as the original did, or leave a comment if the hook does not give the power. No candidate registered: leave the block. exp_drop (block part): the range of 'Experience ranges' when D is above 1 and the item exists, else 0. The engine zeroes it for Silk Touch. The five vanilla-material ores get their items from loot tables: only their experience is here. Furnace recipes: the 29 files of 'Furnace recipe files', written with a throwaway script in target/. Other mods' machines (macerator, pulverizer, grindstone, induction smelter) are not in this port. Done: check-mods passes; ore_processing's scenarios pass; unit tests for count and experience bounds (each D and X, Fortune 0 to 3) and for the choice of item with and without a candidate; the L2 drop and experience scenarios pass.

Size: ~150k tokens.
Covers: ore_drops, nether_coal_ore, nether_diamond_ore, nether_lapis_ore, nether_redstone_ore, nether_emerald_ore, nether_uranium_ore, nether_nikolite_ore, nether_ruby_ore, nether_peridot_ore, nether_sapphire_ore, nether_iridium_ore, nether_sulfur_ore, nether_amber_ore, nether_salt_ore, nether_saltpeter_ore, nether_magnesium_ore, ore_processing
Read first: spec 2.3 Drops and experience, Drop items from other mods, Experience ranges, Furnace recipe files
Java: BlockNetherOres#getDrops, BlockNetherOres#quantityDropped, BlockNetherOres#getExpDrop
Files: mods/rusty_nether_ores/hooks/src/drops.rs, mods/rusty_nether_ores/content/data/rusty_nether_ores/recipe

## Comments

### 2026-12-27T23:19:42Z · @hook-engineer

[hook-engineer] done: Ore experience, drop items from other mods and the 29 furnace recipes are written; unit tests, clippy, check-mods and agent-gate pass. The L2 scenarios have not been run (left to the conductor).
Files: mods/rusty_nether_ores/hooks/src/drops.rs, mods/rusty_nether_ores/content/data/rusty_nether_ores/recipe/coal_from_smelting_minecraft.json, mods/rusty_nether_ores/content/data/rusty_nether_ores/recipe/copper_from_smelting_minecraft.json, mods/rusty_nether_ores/content/data/rusty_nether_ores/recipe/diamond_from_smelting_minecraft.json, mods/rusty_nether_ores/content/data/rusty_nether_ores/recipe/emerald_from_smelting_minecraft.json, mods/rusty_nether_ores/content/data/rusty_nether_ores/recipe/gold_from_smelting_minecraft.json, mods/rusty_nether_ores/content/data/rusty_nether_ores/recipe/iridium_from_smelting_inrustrialcraft_2.json, mods/rusty_nether_ores/content/data/rusty_nether_ores/recipe/iron_from_smelting_minecraft.json, mods/rusty_nether_ores/content/data/rusty_nether_ores/recipe/lapis_from_smelting_minecraft.json, mods/rusty_nether_ores/content/data/rusty_nether_ores/recipe/lead_from_smelting_thermal_expansion.json, mods/rusty_nether_ores/content/data/rusty_nether_ores/recipe/mithril_from_smelting_thermal_expansion.json, mods/rusty_nether_ores/content/data/rusty_nether_ores/recipe/nickel_from_smelting_thermal_expansion.json, mods/rusty_nether_ores/content/data/rusty_nether_ores/recipe/nikolite_from_smelting_rustpower_2.json, mods/rusty_nether_ores/content/data/rusty_nether_ores/recipe/peridot_from_smelting_rustpower_2.json, mods/rusty_nether_ores/content/data/rusty_nether_ores/recipe/platinum_from_smelting_thermal_expansion.json, mods/rusty_nether_ores/content/data/rusty_nether_ores/recipe/redstone_from_smelting_minecraft.json, mods/rusty_nether_ores/content/data/rusty_nether_ores/recipe/ruby_from_smelting_rustpower_2.json, mods/rusty_nether_ores/content/data/rusty_nether_ores/recipe/saltpeter_from_smelting_railcraft.json, mods/rusty_nether_ores/content/data/rusty_nether_ores/recipe/saltpeter_from_smelting_thermal_expansion.json, mods/rusty_nether_ores/content/data/rusty_nether_ores/recipe/sapphire_from_smelting_rustpower_2.json, mods/rusty_nether_ores/content/data/rusty_nether_ores/recipe/silver_from_smelting_rustpower_2.json, mods/rusty_nether_ores/content/data/rusty_nether_ores/recipe/silver_from_smelting_thermal_expansion.json, mods/rusty_nether_ores/content/data/rusty_nether_ores/recipe/steel_from_smelting_railcraft.json, mods/rusty_nether_ores/content/data/rusty_nether_ores/recipe/sulfur_from_smelting_railcraft.json, mods/rusty_nether_ores/content/data/rusty_nether_ores/recipe/sulfur_from_smelting_thermal_expansion.json, mods/rusty_nether_ores/content/data/rusty_nether_ores/recipe/tin_from_smelting_inrustrialcraft_2.json, mods/rusty_nether_ores/content/data/rusty_nether_ores/recipe/tin_from_smelting_rustpower_2.json, mods/rusty_nether_ores/content/data/rusty_nether_ores/recipe/tin_from_smelting_thermal_expansion.json, mods/rusty_nether_ores/content/data/rusty_nether_ores/recipe/tungsten_from_smelting_rustpower_2.json, mods/rusty_nether_ores/content/data/rusty_nether_ores/recipe/uranium_from_smelting_inrustrialcraft_2.json
HOOKS: mod_api Hooks::block_drops -> drops::block_drops -> swaps the ore block for the first loaded mod's item, counted by the Java formula, not with Silk Touch. BlockPart::exp_drop -> drops::Experience -> attached in drops::register to ores with D above 1 whose item exists; the other ores get no part and keep the engine's answer.
Items are looked up by loaded mod at registration (RegistrationContext::mods), not by item: asking the registrar for an item no mod has refuses the whole mod. All candidate and recipe result ids were checked to exist in this repo.
DIFFERENCES: (1) draws come from the module's own LegacyRandom, not the level's: LevelHost has no random. (2) in an explosion the loot table's survives_explosion keeps or loses the whole ore, so its items survive together; the original rolled per item. (3) the items fall as one stack, not one entity each.
NOT RUN: L2 drop, experience and ore_processing scenarios (no live game builds for this agent), so the hooks and recipe conditions are not proven in game. The swap in block_drops has no unit test; only the count, experience and item choice functions have.
CHECK: make check-mods MOD=rusty_nether_ores pass; make agent-gate pass; cargo clippy --all-targets -D warnings pass; cargo test 12 passed (6 in drops.rs).

## Resolution

### 2026-12-27T23:19:43Z · @conductor

Ore experience, drop items from other mods and the 29 furnace recipes are written; unit tests, clippy, check-mods and agent-gate pass. The L2 scenarios have not been run (left to the conductor).
