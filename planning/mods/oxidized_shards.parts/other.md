### Soul Stealer in detail
`EnchantmentSoulStealer`, `CommonProxy#processShard` line 21. Additions to 2.7:
- **Effect**: a kill gives 1 + level souls: 2 to 6 with Soul Stealer I to V. Only the item in the main hand at the kill counts. No other effect, no damage. It is read by "Soul collection in detail"; the enchantment itself does nothing.
- **Goes on** the Vile Sword only, at the table, in the anvil and by a book. A plain book can get it at the table (1.4.7 asks books nothing); that book works on a Vile Sword only.
- **Cost** at level L: `(L-1)*11` to `21 + 10L` (`super.a` is vanilla's `1 + 10L`): 0 to 31, 11 to 41, 22 to 51, 33 to 61, 44 to 71. Weight 10, as Sharpness. An iron sword's enchantability is 14, so the table gives IV at best; V takes two IV in an anvil.
- Goes together with every other enchantment. Not a curse, no treasure.
- **Not from villagers, loot or the creative tabs**: 1.4.7's list of enchanted books is made before mods load and the mod does not add itself (from knowledge of 1.4.7, those classes are not in our archives). Today's creative tab lists every enchantment's books by itself: accepted.
- Port: `data/oxidized_shards/enchantment/soul_stealer.json`: `supported_items` `oxidized_shards:vile_sword`, weight 10, `max_level` 5, `min_cost` {0, 11}, `max_cost` {31, 10}, `anvil_cost` 1 (what 1.4.7 asked for weight 10), slot `mainhand`, no effects, no exclusive set. In the tag `minecraft:in_enchanting_table`, not in `non_treasure`: that one would bring it to villagers and loot. Same shape as `mods/rustpower_2/content/data/rustpower_2/enchantment/disjunction.json`.
- **Test**: `/enchant` refuses another sword and level 6. The table without its chance: `/item modify entity @s weapon.mainhand {function:"minecraft:enchant_with_levels",levels:30,options:"#minecraft:in_enchanting_table"}` on about 40 Vile Swords gives it at least once (about 1 in 5 each), on iron swords never.

### Setting between_Tiers
`SoulShards#preinit` line 100: `general.between_Tiers`, a whole number, default 200, no limits. Read in one place, `ItemShard#a` line 87: the souls a shard gains from a spawner. Despite its name it has nothing to do with the tiers, and the cage does not read it (`TESoulCage` refers to no setting).
- Port: `register_configs` pushes one `Common` config (the window and a dedicated server both read that kind), `config/oxidized_shards.toml`, with a comment, `[general]` and `between_Tiers = 200`. `config_loading` and `config_reloading` hear every mod's file: only `oxidized_shards`'s is read.
- `mods/oxidized_shards/hooks/src/settings.rs`: `between_tiers() -> i32`, 200 until a file is read. A missing, unreadable or negative value gives 200 and one line in the log; above 1024 just fills the shard.
- The other 22 values of the original's file are block and item ids: today's ids are names, so none is ported.

### English names
`SoulShards#init`, lines 118 to 128, and what vanilla named by itself. All of `en_us.json`, written once by `entities-types`:

| Key | Name |
|---|---|
| `block.oxidized_shards.soul_cage` | Soul Cage |
| `block.oxidized_shards.soul_forge` | Soul Forge |
| `block.oxidized_shards.soul_crystal` | Soul Crystal |
| `item.oxidized_shards.vile_dust` | Vile Dust |
| `item.oxidized_shards.corrupted_essence` | Corrupted Essence |
| `item.oxidized_shards.blank_soul_shard` | Soul Shard |
| `item.oxidized_shards.soul_shard` | Soul Shard |
| `item.oxidized_shards.corrupted_ingot` | Corrupted Ingot |
| `item.oxidized_shards.corrupted_fragment` | Corrupted Fragment |
| `item.oxidized_shards.vile_sword` | Vile Sword |
| `enchantment.oxidized_shards.soul_stealer` | Soul Stealer |
| `entity.oxidized_shards.spawned_blaze` | Blaze |
| `entity.oxidized_shards.spawned_skeleton` | Skeleton |
| `entity.oxidized_shards.spawned_wither_skeleton` | Wither Skeleton |
| `entity.oxidized_shards.spawned_zombie` | Zombie |
| `entity.oxidized_shards.spawned_zombie_villager` | Zombie Villager |

### Registrations checked
Every registration of `SoulShards` (`preinit`, `init`, static fields), `ClientProxy#initTextures` and `HandlerGUI` against the outline:

| Kind | Registered | Outlined |
|---|---|---|
| blocks | 3 | 3 |
| items | 7 | 7 |
| entities | 3 | 5 (the special forms are types of their own) |
| block entities | 3 | 3, with their blocks |
| recipes: furnace, shapeless, shaped | 1, 1, 4 | 1, 1, 4 |
| recipes of the soul forge | 7 | 7 |
| enchantments | 1 | 1 |
| GUIs | 1 that can open | 1 |
| event handlers | 1, `LivingDeathEvent` | 1 |
| renderers | 2, both the soul crystal's | 2 |
| textures | 3 | 3 |
| names | 11 | 11, and 5 of entities |
| config | 23: 22 ids, 1 setting | 1 setting |
| world generators, structures, biomes, ores | none | none |
| natural spawns, spawn eggs | none | none |
| multiblocks | none | none |
| packets, keys, commands | none | none |
| own creative tab, sounds, ore dictionary, fuels, achievements, loot | none | a creative tab, decided in "Creative tab" |
