# Thaumcraft 4 part N: decisions of the lead (these win over every other part)

## N1. Final block ids of the port

Variants that change by themselves are states of one block. Shown names are the English names of the original's name list.

- Ores: `cinnabar_ore`, `air_infused_stone`, `fire_infused_stone`, `water_infused_stone`, `earth_infused_stone`, `order_infused_stone`, `entropy_infused_stone`, `amber_bearing_stone`. The frost variant (texture only, never listed) is left out.
- Crystals (`facing`, six ways): `air_crystal_cluster`, `fire_crystal_cluster`, `water_crystal_cluster`, `earth_crystal_cluster`, `order_crystal_cluster`, `entropy_crystal_cluster`, `mixed_crystal_cluster`, `strange_crystals`.
- Woods: `greatwood_log`, `silverwood_log` (`axis`), `silverwood_knot` (`axis`, no item), `greatwood_leaves`, `silverwood_leaves`, `greatwood_planks`, `silverwood_planks`, `greatwood_stairs`, `silverwood_stairs`, `greatwood_slab`, `silverwood_slab`, `greatwood_sapling`, `silverwood_sapling`.
- Plants: `shimmerleaf`, `cinderpearl`, `ethereal_bloom`, `vishroom`, `mana_pod` (`age` 0 to 7, no item).
- Stones: `obsidian_totem` (`charged`; the hidden charged form is a state), `obsidian_tile`, `paving_stone_of_travel`, `paving_stone_of_warding`, `thaumium_block`, `tallow_block`, `arcane_stone_block`, `arcane_stone_bricks`, `golem_fetter` (`active`), `ancient_stone`, `ancient_rock`, `crusted_stone`, `ancient_stone_pedestal`, `arcane_stone_stairs`, `ancient_stone_stairs`, `arcane_stone_slab`, `ancient_stone_slab`, `amber_block`, `amber_bricks`, `warded_glass`.
- Devices of metal: `crucible`, `arcane_alembic`, `vis_charge_relay`, `alchemical_construct`, `advanced_alchemical_construct`, `item_grate` (`open`), `arcane_lamp`, `lamp_of_growth`, `lamp_of_fertility` (`facing`, `charged`), `thaumatorium` (`facing`, `half`, no item: formed), `mnemonic_matrix`, `vis_relay` (`facing`).
- Devices of wood: `arcane_bellows` (`facing`), `arcane_ear` (`facing`, `powered`), `arcane_pressure_plate` (`powered`, `mode`), `arcane_bore_base`, `arcane_bore` (`facing`), `crimson_cult_banner` and `<colour>_thaumic_banner` for the 16 colours (`rotation` 0 to 15 or on a wall).
- Devices of stone: `alchemical_furnace` (`lit`), `arcane_pedestal`, `runic_matrix`, `infusion_pillar` (`half`, `corner`; formed, no item), `wand_recharge_pedestal`, `compound_recharge_focus`, `node_stabilizer`, `advanced_node_stabilizer`, `node_transducer`, `arcane_spa`, `focal_manipulator`, `flux_scrubber` (`facing`).
- Tables: `table`, `research_table` (`facing`, `part`; formed from two tables with scribing tools), `deconstruction_table`, `arcane_worktable`.
- Essentia: `warded_jar`, `void_jar`, `brain_in_a_jar`, `node_in_a_jar`, `essentia_tube`, `essentia_valve` (`open`), `filtered_essentia_tube`, `restricted_essentia_tube`, `directional_essentia_tube`, `essentia_buffer`, `alchemical_centrifuge`, `essentia_crystallizer`, `essentia_reservoir`, `advanced_alchemical_furnace` (formed, no item).
- Others: `hungry_chest`, `arcane_door`, `arcane_levitator`, `magic_mirror`, `essentia_mirror`, `infernal_furnace` (formed; `cell` 0 to 26, no item), `warded_stone` (stands in for a stored block, no item), `<colour>_tallow_candle` for the 16 colours, `old_urn`, `abandoned_crate` (`rarity` 0 to 2).
- Air-like, no item: `aura_node`, `energized_aura_node`, `nitor` (placed by its item), `glimmer_of_light` (lamps, `kind`), `warding_aura`, `static_field`, `sapping_field`, `impassable`, `portable_hole`.
- Taint: `crusted_taint`, `tainted_soil`, `block_of_flesh`, `fibrous_taint`, `tainted_grass`, `tainted_plant`, `spore_stalk` (`mature`).
- Fluids: `flux_goo`, `flux_gas`, `purifying_fluid`, `liquid_death`.
- Eldritch: `eldritch_altar` (`eyes` 0 to 4), `eldritch_obelisk`, `eldritch_capstone`, `glowing_crusted_stone`, `glyphed_stone`, `ancient_doorway`, `ancient_locking_mechanism`, `crusted_opening`, `runed_stone`, `eldritch_portal`, `eldritch_nothing`.
- The magic box is left out: it is never registered with a name or a recipe a player can reach.

## N2. Final item ids of the port

- `wand` (one item: caps, rod, vis per primal, focus and sceptre flag are its data; a staff is a wand with a staff rod). Caps `<iron|gold|copper|silver|thaumium|void>_wand_cap` and `inert_<silver|thaumium|void>_wand_cap`. Rods `<greatwood|obsidian|silverwood|icy|quartz|reed|blaze|bone>_wand_rod`, cores `<same>_staff_core`, `primal_staff_core`. The wooden stick is the base rod.
- Foci `focus_<fire|frost|shock|trade|excavation|hellbat|warding|primal|portable_hole|pech>`, `focus_pouch`. Upgrades are data on the focus.
- Essence: `glass_phial`, `phial_of_essentia`, `ethereal_essence`, `crystallized_essence` (aspect as data).
- Resources: `alumentum`, `nitor`, `thaumium_ingot`, `quicksilver`, `magic_tallow`, `amber`, `enchanted_fabric`, `vis_filter`, `knowledge_fragment`, `mirrored_glass`, `tainted_goo`, `taint_tendril`, `jar_label`, `salis_mundus`, `primal_charm`, `void_metal_ingot`, `void_seed`, `gold_coin`.
- Shards `<air|fire|water|earth|order|entropy|balanced>_shard`. Nuggets: vanilla's iron and copper nuggets are used; ours `tin_nugget`, `silver_nugget`, `lead_nugget`, `quicksilver_drop`, `thaumium_nugget`, `void_metal_nugget`; clusters `native_<iron|copper|tin|silver|lead|gold>_cluster`, `native_cinnabar_cluster`. Tin, silver and lead appear only while another mod's ore tag has an entry.
- Food: `chicken_nugget`, `beef_nugget`, `pork_nugget`, `fish_nugget`, `triple_meat_treat`, `mana_bean` (aspect as data), `zombie_brain`.
- Research: `thaumonomicon`, `thaumometer`, `scribing_tools` (durability is ink), `research_notes` (a discovery once solved).
- Golems: `<straw|wood|tallow|clay|flesh|stone|iron|thaumium>_golem`, `golemancers_bell`, `golem_core_<blank|fill|empty|gather|harvest|guard|decanting|alchemy|chop|use|butcher|sorting|fishing>`, `golem_upgrade_<air|earth|fire|water|order|entropy>`, `golem_<top_hat|spectacles|bowtie|fez|dart_launcher|visor|iron_plating|mace_arm>`, `traveling_trunk`.
- Tools: `iron_arcane_key`, `gold_arcane_key`, `magic_hand_mirror`, `essentia_resonator`, `purifying_bath_salts`, `sanitizing_soap`, `sanity_checker`, `bottled_taint`, `purifying_fluid_bucket`, `liquid_death_bucket`, `eldritch_eye`, `crimson_rites`, `runed_tablet`, `primordial_pearl`, `<common|uncommon|rare>_treasure_bag`.
- Gear: `thaumium_<helmet|chestplate|leggings|boots|shovel|pickaxe|axe|hoe|sword>`, `void_metal_` the same nine, `shovel_of_the_earthmover`, `pickaxe_of_the_core`, `axe_of_the_stream`, `hoe_of_growth`, `sword_of_the_zephyr`, `fortress_<helmet|cuirass|thigh_guards>`, `robe_<chestplate|leggings|boots>`, `void_robe_<hood|robe|leggings>`, `crimson_robe_<hood|robe|leggings>`, `crimson_plate_<helmet|chestplate|leggings>`, `crimson_praetor_<helmet|chestplate|leggings>`, `crimson_boots`, `crimson_blade`, `primal_crusher`, `bone_bow`, primal arrows `<element>_arrow`, `goggles_of_revealing`, `boots_of_the_traveler`, `thaumostatic_harness`, `hover_girdle`, `vis_stone`, `amulet_of_vis_storage`, the runic ring, amulet and girdle and their charged forms, `focus_pouch`, `apprentices_ring`.
- Bauble blanks: `mundane_amulet`, `mundane_ring`, `mundane_belt` (crafted, the base of every bauble). `sinister_lodestone`: points to the nearest dark node (behaviour in partI1).
- Enchantments (data): `thaumrust_4:haste` and `thaumrust_4:repair`, both with the original's levels, not vanilla's efficiency or mending.
- Left out because no player can get them in the original: photo plate, flying carpet, obelisk placer, the old zombie brain subtype, debug items.

## N3. Rules

1. **Baubles.** The four slots (amulet, two rings, belt) are the mod's own: a small screen opened from a button on the inventory, kept with the player, dropped on death, kept with keep inventory.
2. **Two crates.** `src/` holds the rules with no game in it (aspects, tag lookup, research puzzle, vis and node numbers, infusion, essentia flow, golem choices, maze). `hooks/` holds everything that touches the game. Numbers live once, in `src/`.
3. **Saved by player:** discovered aspects and pools, scans, finished research, warp (permanent, normal, temporary), baubles. One file per player, written when it changes, never lost on death.
4. **Aspect data is data:** `content/data/thaumcraft_4/thaumcraft/aspects/*.json` (block, item, tag, entity). Vanilla blocks added after 1.7.10 get tags by rule from their recipe; other mods may add files. The mod reads all of them at load and on `/reload`.
5. **Recipes are data** with their own recipe types: `arcane_shaped`, `arcane_shapeless`, `crucible`, `infusion`, `infusion_enchantment`, `smelting_bonus`. A recipe names the research that opens it.
6. **Research text** is written new, in our own words, from the behaviour. Nothing of the original's prose is copied.
7. **The dimension** (`outer_lands`): one void level, rooms built from the maze when the portal opens, `/locate` not supported, no natural spawning beyond the original's list.
8. **Taint** spreads only from tainted land that world generation or a player made. The biome of a column changes with it, as in the original. The config's switch turns spreading off.
9. **Flux** goo and gas are block states with eight levels, not vanilla fluids that fill caves.
10. **Warded blocks** can be broken by their owner with the wand only. An unloaded or missing owner never locks a server operator out.
11. **Creature textures and models** are our own; sizes and hit boxes follow the original.
12. **No tick storms.** Nodes, tubes, golems and matrices act on their own interval, spread by position; an idle jar, pedestal or pillar does not tick.
13. **Bugs of the original fixed:** a cost that is read but never drawn; the global runic recharge timer (ours is per player); the golem fetter that flips twice on one pulse; the leaf scan's scratch array. Everything else listed under oddities is kept where a player would notice it, dropped where not.
14. **Player-visible text of a machine with nothing to do** follows the original: no error chat lines.

## N4. Order of building

Each phase ends with a mod that builds, loads and plays.

1. Ground: crates, aspects and tags, all plain blocks and items, ores, trees, plants, world generation of those, wood and stone crafting.
2. Wands: wand item and look, nodes and their look, vis drawing, arcane worktable, arcane recipes, foci.
3. Research: scanning, thaumometer, notes and table, thaumonomicon, unlocking, HUD.
4. Alchemy: crucible, furnaces, alembics, jars, tubes, thaumatorium, flux.
5. Infusion and devices: matrix, pedestals, enchanting, mirrors, lamps, levitator, bore, wards, vis relays, gear and baubles.
6. Golems and the trunk.
7. Taint, creatures, warp, champions, structures, loot.
8. Eldritch: obelisks, altar, portal, the Outer Lands, bosses.
