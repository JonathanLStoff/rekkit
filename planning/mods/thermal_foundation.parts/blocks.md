### Overview: authors and licence

- Original: Thermal Foundation 1.7.10R1.2.6 (build 118), `assets/agrarian/mods/ThermalFoundation-[1.7.10]1.2.6-118.jar`, decompiled to `assets/decompiled/ThermalFoundation-[1.7.10]1.2.6-118`. Minecraft 1.7.10, Forge, depends on CoFHCore (`MinecraftForge,CoFHCore`).
- Authors (mcmod.info `authorList` and `credits`): Team CoFH. Site: teamcofh.com.
- Licence: none in the jar (no LICENSE file, no licence text in mcmod.info). Treat as All-Rights-Reserved: write only from behaviour, no code or assets copied. Upstream textures are not copied; new art is needed.
- `mcmod.info` description, for the Rekkit README only: "The foundation of a Thermally enhanced world!"

### Registry: ore blocks

Original: `ThermalFoundation:Ore` (class `BlockOre`), meta 0 to 6. Material rock, sound stone, hardness 3.0, resistance 5.0 for every meta. Creative listing: all seven metas in the main "ThermalFoundation" tab (`TFCreativeTab`, icon copper ore). Each block drops itself (no `getItemDropped` override), keeping its meta (`damageDropped` returns meta). Renders as a full cube, one texture on all six faces, no facing.

| Rekkit id | Original | Harvest (pickaxe) | Light | Redstone | Rarity | Texture (jar path) | Drops |
|---|---|---|---|---|---|---|---|
| `thermal_foundation:copper_ore` [shared: vanilla, see Open questions] | Ore:0 | 1 | 0 | 0 | Common | `textures/blocks/ore/Ore_Copper.png` | itself |
| `thermal_foundation:tin_ore` [shared: thermal_rustpansion owns a tin ore too] | Ore:1 | 1 | 0 | 0 | Common | `textures/blocks/ore/Ore_Tin.png` | itself |
| `thermal_foundation:silver_ore` | Ore:2 | 2 | 4 | 0 | Common | `textures/blocks/ore/Ore_Silver.png` | itself |
| `thermal_foundation:lead_ore` | Ore:3 | 2 | 0 | 0 | Common | `textures/blocks/ore/Ore_Lead.png` | itself |
| `thermal_foundation:nickel_ore` | Ore:4 | 2 | 0 | 0 | Common | `textures/blocks/ore/Ore_Nickel.png` | itself |
| `thermal_foundation:platinum_ore` | Ore:5 | 2 | 4 | 0 | Uncommon | `textures/blocks/ore/Ore_Platinum.png` | itself |
| `thermal_foundation:mithril_ore` | Ore:6 | 3 | 8 | 0 | Rare | `textures/blocks/ore/Ore_Mithril.png` | itself |

Harvest: block default is pickaxe level 2; metas 0 and 1 are level 1, meta 6 is level 3 (from `BlockOre` constructor).

### Registry: storage blocks

Original: `ThermalFoundation:Storage` (class `BlockStorage`), meta 0 to 12. Material iron, sound metal. Full cube, one texture on all faces, no facing. `isNormalCube` and beacon base true, `canCreatureSpawn` false. Creative listing: all 13 metas in the main tab. Each block drops itself, keeping meta. Hardness and blast resistance are per meta (`HARDNESS`, `RESISTANCE` arrays).

| Rekkit id | Original | Hardness | Resistance | Harvest | Light | Weak redstone out | Rarity | Texture (jar path) |
|---|---|---|---|---|---|---|---|---|
| `thermal_foundation:copper_block` [shared: vanilla] | Storage:0 | 5 | 6 | 1 | 0 | 0 | Common | `textures/blocks/storage/Block_Copper.png` |
| `thermal_foundation:tin_block` [shared: thermal_rustpansion] | Storage:1 | 5 | 6 | 1 | 0 | 0 | Common | `.../Block_Tin.png` |
| `thermal_foundation:silver_block` | Storage:2 | 5 | 6 | 2 | 4 | 0 | Common | `.../Block_Silver.png` |
| `thermal_foundation:lead_block` | Storage:3 | 4 | 12 | 2 | 0 | 0 | Common | `.../Block_Lead.png` |
| `thermal_foundation:nickel_block` | Storage:4 | 10 | 6 | 2 | 0 | 0 | Common | `.../Block_Nickel.png` |
| `thermal_foundation:platinum_block` | Storage:5 | 5 | 6 | 2 | 4 | 0 | Uncommon | `.../Block_Platinum.png` |
| `thermal_foundation:mithril_block` | Storage:6 | 30 | 120 | 3 | 8 | 0 | Rare | `.../Block_Mithril.png` |
| `thermal_foundation:electrum_block` | Storage:7 | 4 | 6 | 2 | 0 | 0 | Common | `.../Block_Electrum.png` |
| `thermal_foundation:invar_block` | Storage:8 | 20 | 12 | 2 | 0 | 0 | Common | `.../Block_Invar.png` |
| `thermal_foundation:bronze_block` | Storage:9 | 5 | 6 | 2 | 0 | 0 | Common | `.../Block_Bronze.png` |
| `thermal_foundation:signalum_block` | Storage:10 | 5 | 9 | 2 | 7 | 15 | Uncommon | `.../Block_Signalum.png` |
| `thermal_foundation:lumium_block` | Storage:11 | 5 | 9 | 2 | 15 | 0 | Uncommon | `.../Block_Lumium.png` |
| `thermal_foundation:enderium_block` | Storage:12 | 40 | 120 | 3 | 4 | 0 | Rare | `.../Block_Enderium.png` |

Texture paths are `assets/thermalfoundation/textures/blocks/storage/Block_<Name>.png`. Redstone: only signalum (meta 10) gives a weak signal of 15 on all sides (`isProvidingWeakPower`); none is a strong source. Harvest: block default is level 2; metas 0 and 1 are level 1; metas 6 and 12 are level 3.

### Item blocks

- `ItemBlockOre` (`thermal_foundation:<metal>_ore`): stack of 64, has subtypes, meta = damage (`getMetadata` returns damage), no durability. Display name is `tile.thermalfoundation.ore.<name>.name`. Rarity taken from the ore table above.
- `ItemBlockStorage` (`thermal_foundation:<metal>_block`): same shape, name `tile.thermalfoundation.storage.<name>.name`, rarity from the storage table.
- Registered names in the original: `Ore` and `Storage` (`GameRegistry.registerBlock`, with class). Unlocalised roots: `thermalfoundation.ore`, `thermalfoundation.storage`.

### Ore dictionary names (the shared-tag equivalents)

Each block is registered in the Forge ore dictionary by `ItemHelper.registerWithHandlers`. Map to `c:` tags in the port:
- Ores: `oreCopper, oreTin, oreSilver, oreLead, oreNickel, orePlatinum, oreMithril` → `c:ores/<metal>`.
- Storage: `blockCopper ... blockEnderium` (13) → `c:storage_blocks/<metal>`.
- Ingots from smelting: `ingotCopper` to `ingotMithril`, plus the alloy ingots `ingotElectrum, ingotInvar, ingotBronze, ingotSignalum, ingotLumium, ingotEnderium` → `c:ingots/<metal>`.

### World generation (`assets/thermalfoundation/world/ThermalFoundation-Ores.json`)

Copied to `config/cofh/world/ThermalFoundation-Ores.json` on first start (if `World.GenerateDefaultFiles` is on and the file is absent). Every entry: `uniform` template, all biomes, dimension blacklist -1 and 1 (no Nether, no End), retrogen true. "Vein" = `clusterSize` blocks; "count" = `numClusters` per chunk.

| Entry | Block (meta and weight) | Vein | Count | Y range |
|---|---|---|---|---|
| copper | Ore:0 | 8 | 10 | 40 to 75 |
| copperHigh | Ore:0 | 8 | 8 | 48 to 96 |
| tin | Ore:1 | 8 | 8 | 20 to 55 |
| silver | Ore:2 (80), Ore:3 (20) | 8 | 6 | 5 to 30 |
| lead | Ore:3 (90), Ore:2 (10) | 8 | 8 | 10 to 35 |
| nickel | Ore:4 | 4 | 3 | 5 to 20 |
| platinum | Ore:5 (80), Ore:4 (20), generator `sparse-cluster` | 3 | 1 | 5 to 30 |

Mithril generates nowhere. Copper is generated twice (two bands).

### Config options (ThermalFoundation.java, `configOptions`)

Common file (`cofh/thermalfoundation/common.cfg`):
- `General.FireImmuneDropSulfur` = true: fire-immune mobs have a chance to drop sulfur.
- `World.GenerateDefaultFiles` = true: write the ore json above when none exists (the ThermalExpansion json is renamed over if present).
- `Equipment.DisableAllArmor` = false.
- `Equipment.DisableAllTools` = false.
- `Equipment.ShowDisabledEquipment` = true: hidden equipment still shows in creative and NEI when disabled.

Client file (`cofh/thermalfoundation/client.cfg`):
- `Icons.BlazePowder` = true: blaze powder shows the mod icon; false reverts to vanilla's icon. This is the vanilla item-appearance change.
- `Render.CageyEnder` = false: ender devices render a starfield cage all year (otherwise only at certain times).
- `Interface.CreativeTab.ArmorInCommonTab` = false: armor goes to the main tab instead of its own "Armor" tab.
- `Interface.CreativeTab.ToolsInCommonTab` = false: tools go to the main tab instead of "Tools".

Hard-coded (`TFProps`, not in the config): `dustPyrotheumFuel` = 24000 (pyrotheum fuel value).

### Vanilla recipe changes

- None in `ThermalFoundation`, `BlockOre` or `BlockStorage` itself: no vanilla recipe is removed or replaced.
- Smelting (`BlockOre.postInit`, `ItemHelper.addSmelting`): each ore to its ingot, XP 0.6 copper, 0.7 tin, 0.9 silver, 0.8 lead, 1.0 nickel, 1.0 platinum, 1.5 mithril.
- Storage recipes (`BlockStorage.postInit`, `ItemHelper.addStorageRecipe(block, "ingot<Name>")`): one block to and from nine ingots for all 13 metals. The shapes live in CoFHCore's `ItemHelper`, which is not in this jar, so the exact pattern is not read (assumed nine-ingot 3x3 both ways, to confirm).
- The blaze powder icon swap (`Icons.BlazePowder`) is the only change to a vanilla item's look.

### Creative tab

`TFCreativeTab` (`ThermalFoundation`, label `thermalfoundation.creativeTab`): icon is copper ore (`BlockOre.oreCopper`), shown only if the item is present. Sub-tabs `Armor` and `Tools` (`tabArmor`, `tabTools`) are created when `ArmorInCommonTab` / `ToolsInCommonTab` are false; their icons are invar plate armor and invar pickaxe. The ore and storage blocks all sit on the main tab.

### Open questions (default chosen)

1. Copper ore, copper block and copper ingot are vanilla 26.4.1 things: default to `minecraft:copper_ore`, `minecraft:copper_block`, `minecraft:copper_ingot` (no port, `not_vanilla` not applicable). Copper ingot is not a vanilla id in 26.4.1 unless confirmed: check it is not a TF-only item before dropping it.
2. Tin ore and tin block, and all other metals rustpansion already has as blocks: default thermal_foundation owns the ore and block, rustpansion uses them by `c:` tag and drops its own copies (or marks `shared_with: thermal_foundation`).
3. Rekkit names: `<metal>_ore` and `<metal>_block` (the original's `Storage` name is not used).
4. Storage recipe shape (CoFHCore `ItemHelper`): assumed nine-ingot 3x3 both ways; confirm from CoFHCore before writing the recipe.
5. Licence: none in the jar; default is All-Rights-Reserved, port from behaviour only.
