# Thermal Foundation - outline

Outline of the original, for the porting agents. Detail lives in the parts, named below by file and heading. Every part keeps its own `Class#method` facts. Rekkit ids: `thermal_foundation:<name>`. Vanilla copper ore, block and ingot are kept as vanilla's, and this mod and Thermal Rustpansion meet through shared ore-dictionary tags (c: tags), not through each other's item ids.

## 1. Overview & Version Target

- Original: Thermal Foundation 1.2.6 for Minecraft 1.7.10, archive `assets/decompiled/ThermalFoundation-[1.7.10]1.2.6-118` (textures from the agrarian pack copy). Depends on CoFHCore 3.1.4 (`assets/decompiled/CoFHCore-[1.7.10]3.1.4-329`), whose helpers the lexicon uses.
- Authors and licence: see `thermal_foundation.parts/blocks.md`, heading "Overview: authors and licence". The archive has no licence, so all rights are reserved: we copy behaviour only and draw new art. No vanilla or original texture is recoloured.
- Single version in our packs, so no merge table is needed.

## 2. Systems

- **Ore and metal set** (nine metals, ores, blocks, ingots, dusts, nuggets, gears, tools and armour): `thermal_foundation.parts/blocks.md` (registry, ore dictionary names, config), `thermal_foundation.parts/items.md` (materials, equipment, recipes).
- **Fluids and buckets** (redstone, glowstone, ender, pyrotheum, cryotheum, aerotheum, petrotheum, mana, steam, coal): `thermal_foundation.parts/fluids.md`.
- **Lexicon** (the tome: study screen, transmute screen, ore lists, pickup conversion, integrations): `thermal_foundation.parts/lexicon.md`.
- **Blizz, Blitz and Basalz** (mobs with bolts): `thermal_foundation.parts/mobs.md`.
- Mithril is a registered metal but generates nowhere in the world (see Open questions).

## 3. Machines / devices

None. The original adds no machine; energy and machines are Thermal Rustpansion's.

## 4. Tools, armour, items

Per item: `thermal_foundation.parts/items.md`, headings "ItemBase materials", "Buckets", "Lexicon", "Equipment", "VanillaEquipment". The lexicon is the only item with a screen; see `thermal_foundation.parts/lexicon.md`, heading "Lexicon (tome)".

## 5. World generation & resources

Ore generation, config and the ore list: `thermal_foundation.parts/blocks.md`, heading "World generation" and "Config options". Mithril has an ore entry but no generation.

## 6. Complete registry

Blocks: `thermal_foundation.parts/blocks.md`, headings "Registry: ore blocks", "Registry: storage blocks", "Item blocks". Items: `thermal_foundation.parts/items.md`, heading "Counts". Fluids: `thermal_foundation.parts/fluids.md`, heading "Per fluid". Mobs: `thermal_foundation.parts/mobs.md`, heading "Mob stats".

## 7. Recipes

Vanilla recipe changes: `thermal_foundation.parts/blocks.md`, heading "Vanilla recipe changes". Item recipes: `thermal_foundation.parts/items.md`, heading "Recipes". Integration recipes (energy-based, straw drink handlers, smeltery fuel): `thermal_foundation.parts/lexicon.md`, heading "Integrations", and `thermal_foundation.parts/fluids.md`, heading "Engine and core".

## 8. Hazards

- Lexicon transmute close: the original loses the output slot's items. Our rule: returned to the player (inventory, then dropped at the player).
- Lexicon study or transmute container: the original's cursor clear on a swapped lexicon loses the cursor stack. Our rule: returned to the player.
- Screen server fall-through: the original's server screen dispatch falls into the next case when the tile is not a CoFH tile. Our rule: no fall-through; return nothing.
- Pickup conversion: denying a pickup must not drop the remainder. Leftover count stays on the ground as the original item.
- Interactive fluids (pyrotheum, cryotheum, petrotheum, mana): contact effects as their entries in `thermal_foundation.parts/fluids.md` describe.
- Lexicon whitelist file: a malformed line is ignored, never a crash.
- Packet `CONFIG_SYNC` exists in the original but has no handler; treat it as unused.

## 9. Hooks needed

Mapped to the horizon-hooks table (use it, do not re-read the skill):

| Feature | Hook |
|---|---|
| Blocks, ore blocks, storage blocks | block part on each block |
| Items, lexicon tooltip, buckets | item part |
| Lexicon study and transmute screens | menu part, both screens, server and client |
| Fluids and buckets | fluid part |
| Blizz, Blitz, Basalz | entity part per mob, with declared attributes |
| Ore generation | feature type registered once, configured and placed in content |
| Lexicon pickup conversion | a method of the hooks, returning early for everything not a valid ore |
| Lexicon empower toggle (V key, server-side) | no table row: log as a horizon gap, `horizon: server-side key binding for item toggles`, and keep a fallback |

## 10. Uses from rekkit_core

- `eu` and `pipe` from `crates/rekkit_core/src`: none needed, the foundation has no energy or pipe blocks.
- `crates/rekkit_hooks/src` names: nothing is assumed; the writer checks the listing for the item part and menu part names before using them.
- Ore-dictionary grouping (safe-ore prefixes, lexicon list) is local to this mod unless a second mod needs it; then it goes to core via `make core-need`.

## 11. Open questions (default chosen)

- **Empower key**: keep V (code 47), rebindable. Toggle on the server.
- **Transmute output on close**: returned to the player (see Hazards).
- **Cursor stack on swap**: returned to the player, never cleared.
- **Mithril**: registered metal, generates nowhere (matches the original). Its ingot energy value and transmute entries are kept so the behaviour matches what a player sees if they obtain one.
- **Lexicon list mode**: whitelist (the original default), with the default list written on first load.
- **Pickup conversion window**: 20 ticks since the empowered stamp, as the original.
- **Achievements** granted by pickup conversion: not implemented (no achievement system in the Rekkit runtime); record as an open gap.
- **Thermal Rustpansion sharing**: both mods use ore-dictionary tags only; no direct id links.
- **spec-toc and parts**: `scripts/fleet/spec.py` reads only the mod's own file, not the parts; Thermal Rustpansion does not link its parts either. Parts are named by heading here.

<!-- parts:begin (make spec-merge writes this; edit the part files) -->
## Part details

### blocks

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

### fluids

# Fluids, buckets and drink handlers

Source: `cofh\thermalfoundation\fluid\` (TFFluids, BlockFluid*), `TFItems.preInit` (buckets), `plugins\mfr\` (drink handlers, registered in `MFRPlugin.postInit`). Version 1.7.10 R1.2.6 only. CoFHCore base: `cofh\core\fluid\BlockFluidCoFHBase` (extends BlockFluidClassic) and `BlockFluidInteractive` (adds `addInteraction` pairs and `checkForInteraction`/`interactWithBlock`).

Ids: fluid `thermal_foundation:<name>`, flowing form `thermal_foundation:flowing_<name>`, block `thermal_foundation:fluid_<name>`, bucket `thermal_foundation:bucket_<name>`. Config keys live under `Fluid.<Name>`.

## Potion names (1.7.10 field ids)

Effects are written by name, with level and ticks. Java ids: speed `field_76424_c`, slowness `field_76421_d`, haste `field_76422_e`, mining fatigue `field_76419_f`, strength `field_76420_g`, instant health `field_76432_h`, instant damage `field_76433_i`, jump boost `field_76430_j`, nausea `field_76431_k`, regeneration `field_76428_l`, resistance `field_76429_m`, fire resistance `field_76426_n`, water breathing `field_76427_o`, invisibility `field_76441_p`, blindness `field_76440_q`, night vision `field_76439_r`, hunger `field_76438_s`, weakness `field_76437_t`, poison `field_76436_u`, wither `field_82731_v`, health boost `field_76434_w`, absorption `field_76444_x`, saturation `field_76443_y`.

## Fluid properties (`TFFluids.preInit`)

| Fluid | Rekkit id | Density | Viscosity | Temp | Luminosity | Gaseous | Rarity |
|---|---|---|---|---|---|---|---|
| Redstone | redstone | 1200 | 1500 | 300 | 7 | no | uncommon |
| Glowstone | glowstone | -500 | 100 | 300 | 15 | yes | uncommon |
| Ender | ender | 4000 | 3000 | 300 | 3 | no | uncommon |
| Pyrotheum | pyrotheum | 2000 | 1200 | 4000 | 15 | no | rare |
| Cryotheum | cryotheum | 4000 | 3000 | 50 | 0 | no | rare |
| Aerotheum | aerotheum | -800 | 100 | 300 | 0 | yes | rare |
| Petrotheum | petrotheum | 4000 | 1500 | 400 | 0 | no | rare |
| Mana | mana | 600 | 6000 | 350 | 15 | no | epic |
| Steam | steam | -1000 | 200 | 750 | 0 | yes | common |
| Coal | coal | 900 | 2000 | 300 | 0 | no | common |

Still and flow textures: the TF fluid sheets in the archive (`Fluid_<Name>_Still` and `_Flow`, via CoFHBase). Per-fluid texture paths beyond that: NOT READ (extract-jar-assets).

## Block settings (constructors)

Quanta = `setQuantaPerBlock`; levels = the `LEVELS` constant; tick = `setTickRate`; hardness = `func_149711_c`; light = `func_149713_g` (block opacity slot in this code, not the emitted light; emitted light comes from `getLightValue`); particle = `setParticleColor`.

| Fluid | Class base | Quanta | Levels | Tick | Hardness | Light arg | Particle RGB |
|---|---|---|---|---|---|---|---|
| Redstone | CoFHBase | 8 | 8 | 5 | 100 | 2 | (0.4, 0, 0) |
| Glowstone | CoFHBase | 6 | 6 | 10 | 1 | 0 | (1.0, 0.9, 0.05) |
| Ender | CoFHBase | 4 | 4 | 20 | 2000 | 7 | (0.05, 0.2, 0.2) |
| Pyrotheum | Interactive | 5 | 5 | 10 | 1000 | 1 | (1.0, 0.7, 0.15) |
| Cryotheum | Interactive | 5 | 5 | 15 | 1000 | 1 | (0.15, 0.7, 1.0) |
| Aerotheum | CoFHBase | 6 | 6 | 8 | 1 | 0 | (0.65, 0.65, 0.48) |
| Petrotheum | Interactive | 6 | 6 | 10 | 1000 | 1 | (0.4, 0.3, 0.2) |
| Mana | Interactive | 6 | 6 | 10 | 2000 | 2 | (0.2, 0, 0.4) |
| Steam | CoFHBase | 8 | 8 | 2 | 1 | 0 | (0.9, 0.9, 0.9) |
| Coal | CoFHBase (water material) | 6 | 6 | 10 | 100 | 7 | (0.2, 0.2, 0.2) |

Source-making flags (config, default): Glowstone and Aerotheum: Float, Condense/Dissipate (true). Pyrotheum, Cryotheum, Petrotheum: Fall (true, `enableSourceFall`). Finite or infinite source: NOT READ (BlockFluidClassic base not opened).

## Per fluid

### Redstone (`BlockFluidRedstone`)
- Config `Fluid.Redstone.Effect` default true. Only switch.
- Entities: no effect.
- Redstone output: weak signal = `2 * level + 1` (source = level 0), so 1 to 15. Off when Effect is off.
- Drink `DrinkHandlerRedstone` (straw in MFR): for every active potion effect on the drinker that is not flagged (`func_82720_e`, meaning NOT READ), it is replaced by the same effect with level +1 (capped at level 4, amplifier 3) and duration x2 (capped at 9600 ticks). Then the drinker is set on fire for 2 seconds (`func_70015_d(2)`), with a fake lightning bolt and a fake explosion at their position (no block damage, the `false` flag).

### Glowstone (`BlockFluidGlowstone`)
- Config defaults: `Effect` true, `Condense` true, `Float` true, `MaxHeight` 120.
- Entities (every tick inside): a living entity falling faster than -0.2 blocks/tick has fall speed halved and fall distance capped at 20 (else scaled by 0.95). Every 8 ticks (server, not fire-immune): Speed level 1 (`field_76424_c`) and Jump Boost level 1 (`field_76430_j`) for 120 ticks.
- Source: a source with a 1-in-3 roll becomes glowstone block above `MaxHeight` or at world limit, or floats up when fluid above is flowing. Flow above `MaxHeight` thins to nothing.
- Drink: Speed level 3 for 1200 ticks, Jump Boost level 3 for 1200 ticks, Night Vision level 1 for 1200 ticks (`field_76439_r`).

### Ender (`BlockFluidEnder`)
- Config `Fluid.Ender.Effect` default true.
- Entities: every 8 ticks (server), a random point within 8 blocks in x and z and 0-7 up; if not a solid block, the entity is teleported there.
- No block interactions. Drink `DrinkHandlerEnder`: server only; random point within 128 blocks (`strawEnderRange` 16384 squared); if solid, teleport + `portal.trigger` sound, Nausea level 1 for 300 ticks (`field_76431_k`) and Weakness level 1 for 300 ticks (`field_76437_t`); if not, 1-3 ender pearls drop at feet.

### Pyrotheum (`BlockFluidPyrotheum`, interactive)
- Config `Effect` true, `Fall` true.
- Entities: each non-player creeper explodes (radius 6.0, fire and block damage only with mobGriefing) and is removed. Others: no effect.
- Source falls only into pyrotheum with flow (`meta != 0`), or into a block that is flammable from above.
- Interactions (read, all in `preInit`): stone (`field_150347_e`->`field_150348_b`), grass (`field_150349_c`->`field_150346_d`), `field_150354_m`->`field_150359_w`, water (`field_150355_j`, `field_150358_i`)->`field_150348_b`, `field_150435_aG`->`field_150405_ch`, `field_150432_aD`->`field_150348_b`, `field_150433_aE`->air, snow layer `field_150431_aC`->air. Metas 0-7 of `field_150446_ar` keep their meta into `field_150390_bg`. Vanilla names for these field ids: NOT MAPPED. Any other neighbour: if flammable (`isFlammable` from the neighbour's side, which is true for flammable blocks) it becomes fire (`field_150480_ab`); else if its top is solid and the block above is air, fire goes above it. Interaction sound `random.fizz`, pitch 2.2 +/- 0.8, volume 0.5, 1 in 16.
- Fire: fire spread speed 800 (Effect on, else 0), flammability 0, `isFlammable` true on the four horizontal sides (ForgeDirection ordinal above UP) when the block below is not pyrotheum, fire source true when Effect is on.
- Light 15. Drink `DrinkHandlerPyrotheum`: 15 damage (`InternalPyrotheumDamage`), fire 60 ticks, stores `drankLavaTime` in entity NBT.

### Cryotheum (`BlockFluidCryotheum`, interactive)
- Config `Effect` true, `Fall` true.
- Entities (every tick): motion on any axis over 0.05 (either sign) is scaled by 0.05 (slows falls). Every 8 ticks (server): zombies and creepers are replaced by a snow golem (original removed). Blaze takes 10 damage. Blizz and snow golem get Speed level 1 (`field_76424_c`) and Regeneration level 1 (`field_76428_l`) for 120 ticks. Others take 2 damage (cryotheum damage source, invulnerability time kept).
- Source falls like pyrotheum, with no flammable clause (source falls only into cryotheum with flow, `meta != 0`).
- Interactions (read, `preInit` lines 48-59): `field_150349_c`->`field_150346_d`; water (`field_150355_j`, `field_150358_i`) meta 0 -> `field_150432_aD`, and water with any meta -> `field_150433_aE`; lava (`field_150353_l`, `field_150356_k`) meta 0 -> `field_150343_Z`, and lava -> `field_150348_b`; `field_150362_t`, `field_150329_H`, `field_150480_ab` -> air. Also glowstone block (`TFBlocks.blockFluidGlowstone` meta 0) -> `field_150426_aN`, added at line 60. Any other neighbour: if its top is solid and the block above is air, a snow layer (`field_150431_aC`) goes above it. Vanilla names for these field ids: NOT MAPPED.
- `checkForInteraction` runs each random tick and covers the six sides plus the four diagonal-below/above corners at the same y.
- Drink `DrinkHandlerCryotheum`: 15 damage (`InternalCryotheumDamage`), clears fire, Fire Resistance 9600 ticks (`field_76426_n`).

### Aerotheum (`BlockFluidAerotheum`)
- Config `Effect` true, `Dissipate` true, `Float` true, `MaxHeight` 120 (values under 60 reset to 120).
- Entities (per tick): living entities have horizontal speed capped at 0.1; fall below -0.2 halved; fall distance capped at 20 (else halved). Projectiles: horizontal velocity scaled x1.5 by a gaussian. Every 8 ticks (server, not already fire-immune): Invisibility level 1 for 60 ticks (`field_76441_p`), and Water Breathing level 1 for 600 ticks (`field_76427_o`).
- Source above `MaxHeight` or at world limit condenses away. Source with fluid above floats up (1 in 3).
- Drink `DrinkHandlerAerotheum`: Water Breathing 4800 ticks, Fire Resistance 1200 ticks (`field_76426_n`).

### Petrotheum (`BlockFluidPetrotheum`, interactive)
- Config `Effect` true, `Fall` true, `Extreme` false (`Effect.Extreme`, `preInit`).
- Entities (every 8 ticks, server, no fire resistance): Haste level 3 (`field_76422_e`), Night Vision level 1 (`field_76439_r`), Resistance level 2 (`field_76429_m`), each 600 ticks.
- Interactions (`preInit` lines 41-44): `field_150348_b`, `field_150347_e`, `field_150417_aV`, `field_150341_Y` -> `field_150351_n`. Those are the full pair list. `Extreme` true: a hard stone-material block is broken and the fluid consumed, `dig.stone` 0.9 pitch.
- Drink `DrinkHandlerPetrotheum`: 10 damage (`InternalPetrotheumDamage`), Haste level 4 for 6000 ticks (`field_76422_e`), Resistance level 3 for 6000 ticks (`field_76429_m`).

### Mana (`BlockFluidMana`, interactive)
- Config `Effect` true.
- Entities: every 4 ticks, 1-in-100 roll: random point within 8 blocks in x and z, 0-7 up; if not solid, the entity moves there (living via `CoreUtils.teleportEntityTo`, others with `mob.endermen.portal`).
- Interactions (`preInit` lines 39-44): `field_150346_d` meta 0 -> `field_150349_c`; `field_150346_d` meta 1 -> `field_150346_d` meta 2; `field_150359_w` -> `field_150354_m`; `field_150450_ax` meta -1 -> `field_150439_ay` meta 0; `field_150369_x` meta -1 -> `field_150368_y` meta 0; `field_150458_ak` meta -1 -> `field_150391_bh` meta 0. Vanilla names: NOT MAPPED. Else if the top is solid and the block above is air, a snow layer or fire (50/50). `triggerInteractionEffects` on each conversion.
- Light 15. No drink handler.

### Steam (`BlockFluidSteam`)
- Only `preInit` (registers the block, no config). No effects, interactions, drink or bucket.

### Coal (`BlockFluidCoal`)
- Config `Fluid.Coal.Flammable` default true. `isFlammable`/`getFlammability` return it. `isFireSource` false.
- Entities, interactions, light: none (light arg 7 is the block opacity slot).
- Drink `DrinkHandlerCoal`: Haste level 1 for 1200 ticks (`field_76422_e`), Blindness level 1 for 200 ticks (`field_76440_q`).

## Buckets (`TFItems.preInit`)

One `ItemBucket` ("thermalfoundation", meta = fluid index), each with an ore-dictionary name. Meta: Redstone 0, Glowstone 1, Ender 2, Pyrotheum 3, Cryotheum 4, Mana 5, Coal 6, Aerotheum 7, Petrotheum 8. Ore names: `bucketRedstone`, `bucketGlowstone`, `bucketEnder`, `bucketPyrotheum`, `bucketCryotheum`, `bucketAerotheum`, `bucketPetrotheum`, `bucketMana`, `bucketCoal`. No Steam bucket. The third constructor argument (1, 2 or 3): NOT READ.

Fill: right-click a source with the empty vanilla bucket. Dispenser: `TFFluids.registerDispenserHandlers`.

## Declarations (engine and the mods that use it)

- thermal_rustpansion, still form (`mods/thermal_rustpansion/content/data/thermal_rustpansion/horizon/fluid/cryotheum.json`):
  `{"sprite": "thermal_rustpansion:block/cryotheum_still", "bucket_item": "thermal_rustpansion:cryotheum_bucket", "light_level": 0, "world": {}}`. Keys: `sprite`, `bucket_item`, `light_level`, `world` (empty, so engine defaults). No `flowing`, `tint`. Same shape for the other nine files in that folder (aerotheum, coal, ender, glowstone, mana, petrotheum, pyrotheum, redstone, steam). Tag files also exist at `mods/thermal_rustpansion/content/data/c/tags/fluid/*.json` (ten files, contents NOT READ).
- tconstruct, still form (`mods/tconstruct/content/data/tconstruct/horizon/fluid/molten_iron.json`):
  `{"sprite": "tconstruct:block/molten_iron_still", "tint": 4292465348, "bucket_item": "tconstruct:bucket_molten_iron", "light_level": 0, "world": {"tick_delay": 30}}`. Keys: `sprite`, `tint`, `bucket_item`, `light_level`, `world.tick_delay`. Twenty fluid files in that folder. No `flowing` key in either mod's files, so the flowing form is set by the engine's default `world` block, not by the declaration.
- Engine declaration: `horizon/crates/horizon-mod-package/src/content.rs:945` (`WorldFluid`): `tick_delay` (1 or more, default 5), `drop_off` (1-7, default 1), `slope_find_distance` (1-4, default 4), `source_conversion` (bool), `bucket` (bool), `flowing` (namespaced id). Declared in `data/<id>/horizon/fluid/<name>.json` under `world` (content.rs:5009 shows the shape), or in code via `Registrar::declare_world_fluid` (content.rs:941).
- `FluidLook` (content.rs:999): still texture, tint, `light_level` 0-15, bucket item, optional `world`.

## Engine gaps

Each gap: what the original needs, what the declaration lacks, and the nearest playable form today.

- Rising gas (Aerotheum and Steam: negative density, gaseous). The declaration has no gaseous or rising field. Nearest: a block tick in `thermal_rustpansion` that swaps a source with the air block above it (at 1 in 3 for Aerotheum, as in Java), with the flowing form left to the engine.
- Level counts other than 8 (Glowstone 6, Ender 4, Pyrotheum 5, Cryotheum 5, Petrotheum 6, Mana 6, Coal 6, Aerotheum 6). The declaration's quanta range is 4-8 and only `drop_off` shapes flow. Nearest: declare the nearest level count the engine accepts and match spread with `drop_off`; whether 5 and 6 are accepted by the engine is NOT VERIFIED.
- Displacement (a fluid that pushes another block out of its way, the Java's neighbour replace-in-place). No flag. Nearest: the block tick already planned for the interactions above, which replaces the neighbour with the Java's target block.
- Density, viscosity, temperature, hardness (the Java values in the tables above). No fields. Nearest: `tick_delay` as the viscosity proxy (Java 1500-6000 maps to tick_delay 5-30), and the block's own hardness set in its content file.
- Fall-through for source blocks (Fall flags on Pyrotheum, Cryotheum, Petrotheum). No field. Nearest: a block tick that moves a source one block down into the same fluid with flow, as the Java does.
- Per-entity in-fluid hook. No declaration field. Nearest: a block part `entity_tick` (rekkit's existing path in `thermal_rustpansion`), not a declaration.
- Bucket third argument, finite or infinite sources: NOT READ, no engine gap decided.

## rekkit_core and the mods

- rekkit_core: `crates/rekkit_core/src/pipe/liquid.rs`, `liquid_kinds.rs` (pipes), `crates/rekkit_hooks/src/game.rs` (`fill_fluid`, `drain_fluid`), `page.rs` (`fluid`, `fluid_sprite`), `machine.rs` (`tank`, `set_tanks`). No flowing-fluid helper.
- thermal_rustpansion today: `mods/thermal_rustpansion/content/data/thermal_rustpansion/horizon/fluid/` holds 10 fluid files (see Declarations). `art/gen/fluids.py` generates them (no `flowing` or `world` key found there by grep). Its `src/fluid_effect.rs` holds the `Fluid` enum (10 fluids), `potions`, `motion_in`, `cryotheum_damage`, `teleport_target`, `redstone_power`, `is_stone_like`, `fluid_of_block`. `hooks/src/glue/fluids.rs` runs them from `entity_tick` and `FireSource`, `FluidSignal`, `Petrotheum` parts. A builder should reuse these functions and `entity_tick`, not add a second copy.
- `fluid_effect.rs` matches the Java for Aerotheum: invisibility 60 ticks (`field_76441_p`). The earlier "discrepancy" note (Java Fire Resistance) was wrong and is removed. Its Glowstone drink and Coal drink are covered above.
- Tanks and buckets: `set_tanks`, `fill_fluid`, `drain_fluid` cover fill/drain only.

## Open points

- Vanilla effect names for the Java ids in the interaction tables (Pyrotheum, Cryotheum, Petrotheum, Mana): NOT MAPPED.
- Finite/infinite source behaviour: NOT READ.
- Bucket third argument: NOT READ.
- `DrinkHandlerRedstone` flag `func_82720_e`: NOT READ.
- Per-fluid texture paths and tconstruct fluid contents beyond `molten_iron`: NOT READ.
- Potion id mapping for the in-game check: to be confirmed in game, not assumed.

### items

### TFItems, Equipment, VanillaEquipment

Source: `assets/decompiled/ThermalFoundation-[1.7.10]1.2.6-118`, classes `TFItems` (preInit/initialize/postInit), `Equipment` (enum, 9 metals), `VanillaEquipment` (enum, 5 vanilla tool sets). Read: the three classes in full. Not read: `ItemLexicon`, `ItemBase`, `ItemBucket`, the `*Adv` tool and armour classes (CoFHCore, not in this decompile), `ItemHelper` recipe shapes, `TFProps` values.

Rekkit id pattern: `thermal_foundation:<snake_name>`. Java has no item metadata for equipment; the registry name is given instead.

#### Counts

- Buckets: 9. Lexicon: 1. ItemBase materials: 74 (dusts 28, crystal 1, ingots 13, nuggets 14, gears 15, rods 3). `TFItems` addItem/addOreDictItem calls: 83 (9 bucket + 74 material; counted by script over `preInit`, 83 call lines).
- Equipment: 9 metals x 13 = 117. Vanilla-set items registered by TF: 17 (Wood 2, Stone 4, Iron 3, Diamond 4, Gold 4).
- Total registered TF items: 218 (83 TFItems calls, lexicon 1, equipment 117, vanilla-set 17).
- No coins, hammers, shields, wrench or fluid cells in this version. Hammer check: `find` for `Hammer` in the ThermalFoundation decompile returns nothing; Equipment registers none.

#### ItemBase materials (`itemMaterial`, tab `tabCommon`, one row per `addItem` / `addOreDictItem` call on `itemMaterial` in `TFItems.preInit`)

Rows: 74 (= 74 calls counted in `TFItems.preInit`; buckets are separate). Meta is the first argument. Rarity is the third argument as passed (0 common, 1 uncommon, 2 rare, 3 epic; `ItemBase` mapping not read). Display names: `en_US.lang` key `item.thermalfoundation.material.<ore name>.name`. Textures: `items/material/<ore name capitalised>.png` (`DustBlaze.png` is in the jar but no call registers it). Stack size: TFItems sets none, so 64 (`ItemBase` not read). Rekkit id: `<metal>_<kind>`. Ore dictionary: the call name plus any `OreDictionary.registerOre` in `preInit`. Vanilla owns `minecraft:iron_ingot`, `minecraft:gold_ingot`, `minecraft:gold_nugget`, so TF registers none of those; `ingotCopper` (meta 64) is a TF call but the vanilla copper ingot is used, so it is skipped in features.json.

| Rekkit id | Java field | Meta | Display name | Rarity | Ore dictionary | Texture | Stack | features.json |
|---|---|---|---|---|---|---|---|---|
| `thermal_foundation:coal_dust` | dustCoal | 2 | Pulverized Coal | common | dustCoal, dyeBlack | material/DustCoal.png | 64 | yes |
| `thermal_foundation:charcoal_dust` | dustCharcoal | 3 | Pulverized Charcoal | common | dustCharcoal, dyeBlack | material/DustCharcoal.png | 64 | yes |
| `thermal_foundation:obsidian_dust` | dustObsidian | 4 | Pulverized Obsidian | common | dustObsidian | material/DustObsidian.png | 64 | yes |
| `thermal_foundation:sulfur_dust` | dustSulfur | 16 | Sulfur | common | dustSulfur, dyeYellow | material/DustSulfur.png | 64 | yes |
| `thermal_foundation:niter_dust` | dustNiter | 17 | Niter | common | dustNiter, dustSaltpeter | material/DustNiter.png | 64 | yes |
| `thermal_foundation:cinnabar_crystal` | crystalCinnabar | 20 | Cinnabar | common | crystalCinnabar | material/CrystalCinnabar.png | 64 | yes |
| `thermal_foundation:iron_dust` | dustIron | 0 | Pulverized Iron | common | dustIron | material/DustIron.png | 64 | yes |
| `thermal_foundation:gold_dust` | dustGold | 1 | Pulverized Gold | common | dustGold | material/DustGold.png | 64 | yes |
| `thermal_foundation:copper_dust` | dustCopper | 32 | Pulverized Copper | common | dustCopper | material/DustCopper.png | 64 | yes |
| `thermal_foundation:tin_dust` | dustTin | 33 | Pulverized Tin | common | dustTin | material/DustTin.png | 64 | yes |
| `thermal_foundation:silver_dust` | dustSilver | 34 | Pulverized Silver | common | dustSilver | material/DustSilver.png | 64 | yes |
| `thermal_foundation:lead_dust` | dustLead | 35 | Pulverized Lead | common | dustLead | material/DustLead.png | 64 | yes |
| `thermal_foundation:nickel_dust` | dustNickel | 36 | Pulverized Ferrous Metal | common | dustNickel | material/DustNickel.png | 64 | yes |
| `thermal_foundation:platinum_dust` | dustPlatinum | 37 | Pulverized Shiny Metal | uncommon | dustPlatinum | material/DustPlatinum.png | 64 | yes |
| `thermal_foundation:mithril_dust` | dustMithril | 38 | Pulverized Mana Infused Metal | rare | dustMithril | material/DustMithril.png | 64 | yes |
| `thermal_foundation:electrum_dust` | dustElectrum | 39 | Electrum Blend | common | dustElectrum | material/DustElectrum.png | 64 | yes |
| `thermal_foundation:invar_dust` | dustInvar | 40 | Invar Blend | common | dustInvar | material/DustInvar.png | 64 | yes |
| `thermal_foundation:bronze_dust` | dustBronze | 41 | Bronze Blend | common | dustBronze | material/DustBronze.png | 64 | yes |
| `thermal_foundation:signalum_dust` | dustSignalum | 42 | Signalum Blend | uncommon | dustSignalum | material/DustSignalum.png | 64 | yes |
| `thermal_foundation:lumium_dust` | dustLumium | 43 | Lumium Blend | uncommon | dustLumium | material/DustLumium.png | 64 | yes |
| `thermal_foundation:enderium_dust` | dustEnderium | 44 | Enderium Blend | rare | dustEnderium | material/DustEnderium.png | 64 | yes |
| `thermal_foundation:copper_ingot` | ingotCopper | 64 | Copper Ingot | common | ingotCopper | material/IngotCopper.png | 64 | skip (vanilla copper ingot) |
| `thermal_foundation:tin_ingot` | ingotTin | 65 | Tin Ingot | common | ingotTin | material/IngotTin.png | 64 | yes |
| `thermal_foundation:silver_ingot` | ingotSilver | 66 | Silver Ingot | common | ingotSilver | material/IngotSilver.png | 64 | yes |
| `thermal_foundation:lead_ingot` | ingotLead | 67 | Lead Ingot | common | ingotLead | material/IngotLead.png | 64 | yes |
| `thermal_foundation:nickel_ingot` | ingotNickel | 68 | Ferrous Ingot | common | ingotNickel | material/IngotNickel.png | 64 | yes |
| `thermal_foundation:platinum_ingot` | ingotPlatinum | 69 | Shiny Ingot | uncommon | ingotPlatinum | material/IngotPlatinum.png | 64 | yes |
| `thermal_foundation:mithril_ingot` | ingotMithril | 70 | Mana Infused Ingot | rare | ingotMithril | material/IngotMithril.png | 64 | yes |
| `thermal_foundation:electrum_ingot` | ingotElectrum | 71 | Electrum Ingot | common | ingotElectrum | material/IngotElectrum.png | 64 | yes |
| `thermal_foundation:invar_ingot` | ingotInvar | 72 | Invar Ingot | common | ingotInvar | material/IngotInvar.png | 64 | yes |
| `thermal_foundation:bronze_ingot` | ingotBronze | 73 | Bronze Ingot | common | ingotBronze | material/IngotBronze.png | 64 | yes |
| `thermal_foundation:signalum_ingot` | ingotSignalum | 74 | Signalum Ingot | uncommon | ingotSignalum | material/IngotSignalum.png | 64 | yes |
| `thermal_foundation:lumium_ingot` | ingotLumium | 75 | Lumium Ingot | uncommon | ingotLumium | material/IngotLumium.png | 64 | yes |
| `thermal_foundation:enderium_ingot` | ingotEnderium | 76 | Enderium Ingot | rare | ingotEnderium | material/IngotEnderium.png | 64 | yes |
| `thermal_foundation:iron_nugget` | nuggetIron | 8 | Iron Nugget | common | nuggetIron | material/NuggetIron.png | 64 | yes |
| `thermal_foundation:tin_nugget` | nuggetTin | 97 | Tin Nugget | common | nuggetTin | material/NuggetTin.png | 64 | yes |
| `thermal_foundation:silver_nugget` | nuggetSilver | 98 | Silver Nugget | common | nuggetSilver | material/NuggetSilver.png | 64 | yes |
| `thermal_foundation:lead_nugget` | nuggetLead | 99 | Lead Nugget | common | nuggetLead | material/NuggetLead.png | 64 | yes |
| `thermal_foundation:nickel_nugget` | nuggetNickel | 100 | Ferrous Nugget | common | nuggetNickel | material/NuggetNickel.png | 64 | yes |
| `thermal_foundation:platinum_nugget` | nuggetPlatinum | 101 | Shiny Nugget | uncommon | nuggetPlatinum | material/NuggetPlatinum.png | 64 | yes |
| `thermal_foundation:mithril_nugget` | nuggetMithril | 102 | Mana Infused Nugget | rare | nuggetMithril | material/NuggetMithril.png | 64 | yes |
| `thermal_foundation:electrum_nugget` | nuggetElectrum | 103 | Electrum Nugget | common | nuggetElectrum | material/NuggetElectrum.png | 64 | yes |
| `thermal_foundation:invar_nugget` | nuggetInvar | 104 | Invar Nugget | common | nuggetInvar | material/NuggetInvar.png | 64 | yes |
| `thermal_foundation:bronze_nugget` | nuggetBronze | 105 | Bronze Nugget | common | nuggetBronze | material/NuggetBronze.png | 64 | yes |
| `thermal_foundation:signalum_nugget` | nuggetSignalum | 106 | Signalum Nugget | uncommon | nuggetSignalum | material/NuggetSignalum.png | 64 | yes |
| `thermal_foundation:lumium_nugget` | nuggetLumium | 107 | Lumium Nugget | uncommon | nuggetLumium | material/NuggetLumium.png | 64 | yes |
| `thermal_foundation:enderium_nugget` | nuggetEnderium | 108 | Enderium Nugget | rare | nuggetEnderium | material/NuggetEnderium.png | 64 | yes |
| `thermal_foundation:iron_gear` | gearIron | 12 | Iron Gear | common | gearIron | material/GearIron.png | 64 | yes |
| `thermal_foundation:gold_gear` | gearGold | 13 | Gold Gear | common | gearGold | material/GearGold.png | 64 | yes |
| `thermal_foundation:copper_gear` | gearCopper | 128 | Copper Gear | common | gearCopper | material/GearCopper.png | 64 | yes |
| `thermal_foundation:tin_gear` | gearTin | 129 | Tin Gear | common | gearTin | material/GearTin.png | 64 | yes |
| `thermal_foundation:silver_gear` | gearSilver | 130 | Silver Gear | common | gearSilver | material/GearSilver.png | 64 | yes |
| `thermal_foundation:lead_gear` | gearLead | 131 | Lead Gear | common | gearLead | material/GearLead.png | 64 | yes |
| `thermal_foundation:nickel_gear` | gearNickel | 132 | Ferrous Gear | common | gearNickel | material/GearNickel.png | 64 | yes |
| `thermal_foundation:platinum_gear` | gearPlatinum | 133 | Shiny Gear | uncommon | gearPlatinum | material/GearPlatinum.png | 64 | yes |
| `thermal_foundation:mithril_gear` | gearMithril | 134 | Mana Infused Gear | rare | gearMithril | material/GearMithril.png | 64 | yes |
| `thermal_foundation:electrum_gear` | gearElectrum | 135 | Electrum Gear | common | gearElectrum | material/GearElectrum.png | 64 | yes |
| `thermal_foundation:invar_gear` | gearInvar | 136 | Invar Gear | common | gearInvar | material/GearInvar.png | 64 | yes |
| `thermal_foundation:bronze_gear` | gearBronze | 137 | Bronze Gear | common | gearBronze | material/GearBronze.png | 64 | yes |
| `thermal_foundation:signalum_gear` | gearSignalum | 138 | Signalum Gear | uncommon | gearSignalum | material/GearSignalum.png | 64 | yes |
| `thermal_foundation:lumium_gear` | gearLumium | 139 | Lumium Gear | uncommon | gearLumium | material/GearLumium.png | 64 | yes |
| `thermal_foundation:enderium_gear` | gearEnderium | 140 | Enderium Gear | rare | gearEnderium | material/GearEnderium.png | 64 | yes |
| `thermal_foundation:pyrotheum_dust` | dustPyrotheum | 512 | Pyrotheum Dust | rare | dustPyrotheum | material/DustPyrotheum.png | 64 | yes |
| `thermal_foundation:cryotheum_dust` | dustCryotheum | 513 | Cryotheum Dust | rare | dustCryotheum | material/DustCryotheum.png | 64 | yes |
| `thermal_foundation:aerotheum_dust` | dustAerotheum | 514 | Aerotheum Dust | rare | dustAerotheum | material/DustAerotheum.png | 64 | yes |
| `thermal_foundation:petrotheum_dust` | dustPetrotheum | 515 | Petrotheum Dust | rare | dustPetrotheum | material/DustPetrotheum.png | 64 | yes |
| `thermal_foundation:mana_dust` | dustMana | 516 | Mana Dust | epic | dustMana | material/DustMana.png | 64 | yes |
| `thermal_foundation:blizz_rod` | rodBlizz | 1024 | Blizz Rod | common | rodBlizz | material/RodBlizz.png | 64 | yes |
| `thermal_foundation:blizz_dust` | dustBlizz | 1025 | Blizz Powder | common | dustBlizz | material/DustBlizz.png | 64 | yes |
| `thermal_foundation:blitz_rod` | rodBlitz | 1026 | Blitz Rod | common | rodBlitz | material/RodBlitz.png | 64 | yes |
| `thermal_foundation:blitz_dust` | dustBlitz | 1027 | Blitz Powder | common | dustBlitz | material/DustBlitz.png | 64 | yes |
| `thermal_foundation:basalz_rod` | rodBasalz | 1028 | Basalz Rod | common | rodBasalz | material/RodBasalz.png | 64 | yes |
| `thermal_foundation:basalz_dust` | dustBasalz | 1029 | Basalz Powder | common | dustBasalz | material/DustBasalz.png | 64 | yes |

#### Buckets (`itemBucket`, meta, rarity from the third argument; coal has none)

| Name | Meta | Rekkit id | Fluid | Rarity |
|---|---|---|---|---|
| bucketRedstone | 0 | `bucket_redstone` | redstone | 1 |
| bucketGlowstone | 1 | `bucket_glowstone` | glowstone | 1 |
| bucketEnder | 2 | `bucket_ender` | ender | 2 |
| bucketPyrotheum | 3 | `bucket_pyrotheum` | pyrotheum | 2 |
| bucketCryotheum | 4 | `bucket_cryotheum` | cryotheum | 2 |
| bucketMana | 5 | `bucket_mana` | mana | 3 |
| bucketCoal | 6 | `bucket_coal` | coal | 0 |
| bucketAerotheum | 7 | `bucket_aerotheum` | aerotheum | 2 |
| bucketPetrotheum | 8 | `bucket_petrotheum` | petrotheum | 2 |

Ore dict is the `bucket<Name>` name. Textures: `items/bucket/Bucket<Name>.png` (some have `.mcmeta`). Stack size: not set in `TFItems`; default 1 for a bucket (confirm in `ItemBucket`).

Fluid buckets are registered with `BucketHandler` and `FluidContainerRegistry` (fluids in `TFFluids`, not this part).

#### Lexicon

`thermal_foundation:lexicon`, from `ItemLexicon` registered as `lexicon`, unlocalized `tome` / `lexicon`. No metadata, stack 1 (its empowered state is NBT). Texture `items/tome/Lexicon.png`. Opens the study and transmute GUIs (classes outside this part). Recipe below.

#### Equipment (9 metals, `Equipment` enum)

Constructor order: `(harvest, uses, speed, damage, enchant, armour factor, armour reduction[helmet, chest, legs, boots])`.

| Metal | Harvest | Uses | Speed | Damage | Enchant | Armour factor | Reduction h/c/l/b | Repair ingot |
|---|---|---|---|---|---|---|---|---|
| Copper | 1 | 175 | 4.0 | 0.75 | 6 | 6 | 1/3/3/1 | ingotCopper |
| Tin | 1 | 200 | 4.5 | 1.0 | 7 | 8 | 1/4/3/1 | ingotTin |
| Silver | 2 | 200 | 6.0 | 1.5 | 20 | 11 | 2/4/4/1 | ingotSilver |
| Lead | 1 | 150 | 5.0 | 1.0 | 9 | 15 | 2/5/4/3 | ingotLead |
| Nickel | 2 | 300 | 6.5 | 2.5 | 18 | 15 | 2/5/5/2 | ingotNickel |
| Electrum | 0 | 100 | 14.0 | 0.5 | 30 | 8 | 2/4/4/2 | ingotElectrum |
| Invar | 2 | 450 | 7.0 | 3.0 | 16 | 21 | 2/7/5/2 | ingotInvar |
| Bronze | 2 | 500 | 6.0 | 2.0 | 15 | 18 | 3/6/6/2 | ingotBronze |
| Platinum | 4 | 1700 | 9.0 | 4.0 | 9 | 40 | 3/8/6/3 | ingotPlatinum |

Derived per metal (from the constructor): luck bonus = harvest / 2 (int). Speed bonus on the fishing rod = (int)(speed / 5). Bow arrow damage = 1 + damage / 8; bow arrow speed fixed at 2.0.

Armour durability per piece = factor x (11, 16, 15, 13) for helmet, chest, legs, boots (the usual armour formula, not read here).
- Copper 66/96/90/78; Tin 88/128/120/104; Silver 121/176/165/143; Lead 165/240/225/195; Nickel 165/240/225/195; Electrum 88/128/120/104; Invar 231/336/315/273; Bronze 198/288/270/234; Platinum 440/640/600/520.
- Toughness 0. Armour pieces stack 1, tools stack 1.

Weight attributes (Lead and Platinum only), applied to each armour piece as `AttributeModifier`:
- Lead ("lead weight bonus"): knockback resistance +0.25 on every piece; movement speed -0.15 (multiply total) on every piece.
- Platinum ("platinum weight bonus"): knockback resistance +0.2 helmet, +0.25 chest, +0.25 legs, +0.2 boots; movement speed -0.08 (multiply total) on every piece.

Items per metal (`<metal>_` prefix; registry name in brackets):
- Armour: `helmet` [armor.helmet<Name>], `chestplate` [armor.plate<Name>], `leggings` [armor.legs<Name>], `boots` [armor.boots<Name>]. Armour textures `armor/<Name>_1.png` and `_2.png`; item sprites `items/armor/<lower>/<Name><Piece>.png`.
- Tools: `sword`, `shovel`, `pickaxe`, `axe`, `hoe`, `shears`, `fishing_rod` [tool.fishingRod<Name>], `sickle`, `bow` [tool.bow<Name>]. Durability = uses above. Sprites `items/tool/<lower>/<Name><Tool>.png`. Bows have `_0`, `_1`, `_2` pull frames; fishing rods have `_Uncast` and `_Cast`.
- Repair: the metal's ingot (`setRepairIngot`). Tool classes `ItemSwordAdv`, `ItemShovelAdv`, `ItemPickaxeAdv`, `ItemAxeAdv`, `ItemHoeAdv`, `ItemShearsAdv`, `ItemFishingRodAdv`, `ItemSickleAdv`, `ItemBowAdv`, `ItemArmorAdv`. Their behaviour (what a sickle breaks, bow draw speed, rod speed) is in CoFHCore, not read: open question.

Creative tabs: armour `tabArmor`, tools `tabTools`.

#### VanillaEquipment (vanilla material sets, `VanillaEquipment` enum)

Tool material values come from vanilla's `ToolMaterial` (not in this decompile; vanilla 1.7.10 values, verify): Wood 0/59/2.0/0/15, Stone 1/131/4.0/1.0/5, Iron 2/250/6.0/2.0/14, Diamond (EMERALD) 3/1561/8.0/3.0/10, Gold 0/32/12.0/0.0/22.

| Set | Repair | TF items registered | Vanilla item used |
|---|---|---|---|
| Wood | `plankWood` | shears, sickle | fishing rod, bow (no TF item, no recipe) |
| Stone | `cobblestone` | shears, fishing rod, sickle, bow | none |
| Iron | `ingotIron` | fishing rod, sickle, bow | shears (`Items.shears`) |
| Diamond | `gemDiamond` | shears, fishing rod, sickle, bow | none |
| Gold | `ingotGold` | shears, fishing rod, sickle, bow | none |

Names: `wood_shears`, `wood_sickle`, `stone_shears`, `stone_fishing_rod`, `stone_sickle`, `stone_bow`, and so on. Derived bow arrow damage = 1 + damage/8 with arrow speed 1.0. Luck and speed bonuses from the same formulas.

#### Config (`Equipment.<Name>...`, default true unless stated)

- `Equipment.<Metal>.Armor` gates the four armour recipes and creative visibility.
- `Equipment.<Metal>.Tools.{Sword,Shovel,Pickaxe,Axe,Hoe,Shears,FishingRod,Sickle,Bow}` gate each tool's recipe and creative visibility. Items are always registered.
- `Equipment.<Wood|Stone|Iron|Diamond|Gold>.Tools.{Shears,FishingRod,Sickle,Bow}` gate those; Iron has no shears key, Wood has no fishing rod or bow key (both recipes never register).
- Global switches: `TFProps.disableAllArmor`, `TFProps.disableAllTools` (both off the armour or tool recipes), `TFProps.showDisabledEquipment` (show disabled items in creative). Defaults read from `TFProps`: `showDisabledEquipment` **true** (corrected from false), `disableAllArmor` and `disableAllTools` false.

#### Recipes (all `ItemHelper`, shapes from `TFItems.postInit` and `Equipment.postInitv`)

Lexicon, shaped: row1 ` D `, row2 `GBI`, row3 ` R `. D diamond, G `ingotGold`, B book (vanilla `Items` field `field_151122_aG`, confirm the item), I `ingotIron`, R `dustRedstone`.

Dust mixes, shapeless (output x2 unless noted):
- Pyrotheum x2: `dustCoal`, `dustSulfur`, `dustRedstone`, blaze powder (vanilla).
- Cryotheum x2: snowball (vanilla), `dustSaltpeter`, `dustRedstone`, `dustBlizz`.
- Aerotheum x2: sand, `dustSaltpeter`, `dustRedstone`, `dustBlitz`.
- Petrotheum x2: a vanilla item (`field_151119_aD`, identify before coding), `dustObsidian`, `dustRedstone`, `dustBasalz`.
- Blizz dust x2 from `rodBlizz`; Blitz dust x2 from `rodBlitz`; Basalz dust x2 from `rodBasalz`.
- Electrum x2: `dustGold` + `dustSilver`.
- Invar x3: `dustIron`, `dustIron`, `dustNickel`.
- Bronze x4: `dustCopper` x3 + `dustTin`.
- Signalum x4: `dustCopper` x3, `dustSilver`, `bucketRedstone`.
- Lumium x4: `dustTin` x3, `dustSilver`, `bucketGlowstone`.
- Enderium x4: `dustTin` x2, `dustSilver`, `dustPlatinum`, `bucketEnder`.
- The bucket is consumed and no empty bucket is returned (no container handler in the registration).

Smelting, all xp 0.0: ingot to dust for iron, gold, copper, tin, silver, lead, nickel, platinum, mithril, electrum, invar, bronze, signalum, lumium (14). Enderium has no smelting recipe.

Furnace fuel: `dustPyrotheum` burns for `TFProps.dustPyrotheumFuel` (value not read).

Storage, two-way (ingot to 9 nuggets and back), 14 metals: iron, copper, tin, silver, lead, nickel, platinum, mithril, electrum, invar, bronze, signalum, lumium, enderium.
Reverse storage, block to 9 ingots, 13 metals (`blockCopper` to `blockEnderium`; the block items are in `BlockStorage`, not this part).

Gear recipes, `addGearRecipe(gear, ingot)`, 15 gears: iron, gold, and the 13 metals. Shape lives in `ItemHelper` (CoFHCore), not read.

Equipment per enabled metal and tool (`I` = repair ingot, `S` = `stickWood`, `#` = string):
- Helmet `III` / `I I`; chestplate `I I` / `III` / `III`; leggings `III` / `I I` / `I I`; boots `I I` / `I I`.
- Sword `I`,`I`,`S`; shovel `I`,`S`,`S`; pickaxe `III`, ` S `, ` S `; axe `II`, `IS`, ` S`; hoe `II`, ` S`, ` S`.
- Shears ` I` / `I `.
- Fishing rod `  I`, ` I#`, `S #` (string `#`).
- Sickle ` I `, `  I`, `SI `.
- Bow ` I#`, `S #`, ` I#` (string `#`).
- Wood, Stone, Diamond, Gold, Iron: the same tool shapes with the set's repair item (Wood shears and sickle, Stone/Diamond/Gold/Iron as the table above).

#### Open questions (default chosen)

- Copper nugget and copper ingot: `minecraft:copper_ingot` is vanilla, so TF's copper ingot is `shared_with` vanilla and its dust and gear stay TF. Default: use vanilla's copper ingot and copper nugget; TF registers no copper nugget of its own.
- The thermal_rustpansion mod already has its own copies (`bronze_ingot`, `copper_dust`, `bronze_sword`, `copper_bow`, `bronze_gear`, etc.) under its own namespace, with `c:ingots/*`, `c:dusts/*`, `c:gears/*` and `c:ores/*` tags. Default: TF keeps its own `thermal_foundation:` items and does not use `shared_with`; both mods use the same `c:` tags as the bridge. Rekkit core has no materials module (only `eu` and `pipe`), so nothing shared exists there.
- Bucket rarity and stack size, gear shape, tool and armour behaviour (`ItemSickleAdv`, `ItemBowAdv` draw speed, fishing rod speed, `ItemLexicon`): not read; need CoFHCore classes.
- Vanilla book and petrotheum ingredient field IDs: identify in the decompile before coding.

### lexicon

### Lexicon (tome), study and transmute screens, ore lists, pickup, integrations

Source: `assets/decompiled/ThermalFoundation-[1.7.10]1.2.6-118`. Textures from `assets/agrarian/mods/ThermalFoundation-[1.7.10]1.2.6-118.jar`. Values marked NOT READ were not in the decompiled set or were not reached.

- **Item: the Lexicon** (`cofh\thermalfoundation\item\ItemLexicon.java`). Stack size 1, max damage 1 (not stackable, no durability bar). Creative tab common. Item texture `assets/thermalfoundation/textures/items/tome/Lexicon.png`, 16x16. Two states from NBT boolean `Empowered`: normal and empowered. Creative lists only the normal state. Names: `item.thermalfoundation.tome.lexicon` and `...lexicon.empowered`.
- **Opening a screen** (`func_77659_a`, right-click use). Ignored for fake players. Opens only on the server and only when the sorted ore-name list is non-empty. Normal state opens the Study screen (GUI id 1). Empowered opens the Transmute screen (GUI id 2). Sneak is not checked by the item: sneak only changes the tooltip.
- **Empower toggle**: key binding `KeyBindingEmpower` (CoFHCore). Default key: keyboard code 47 (V), set in CoFHCore's client proxy (`ProxyClient#KEYBINDING_EMPOWER`, label `key.cofh.empower` = "Empower/Quell Item"). It is a toggle, not a hold: the client side checks that the player holds an empowerable item, then the server flips that held item's state and calls `onStateChange` (`KeyBindingEmpower#keyPressServer`). Works with the key on the server side, so no client mod is needed for the toggle. On toggle `onStateChange` plays `ambient.weather.thunder` (volume 0.4, pitch 1.0) when empowered, `random.orb` (0.2, 0.6) when normal.
- **Tooltip** (`func_77624_a`): with shift held, shows one info line (`info.thermalfoundation.tome.lexicon.1`), then a state line (`.2` normal / `.4` empowered) and a press line with the key name and `.3` / `.5`. Without shift, only the "hold shift for details" line.
- **Empowered effects**: while empowered, the item stamps the player's entity data key `cofh.LexiconUpdate` with the world time each tick, both when held (`func_77663_a`) and when worn on the belt (`onWornTick`). Pickup conversion (below) reads that stamp.
- **Bauble**: IBauble, slot type BELT, can equip and unequip always, no equip effects.
- **Item inventory**: `getSizeInventory` returns 3. Storage: the three slots are saved into the stack's own NBT whenever they change (`InventoryContainerItemWrapper#func_70296_d`), so they persist with the item. Close: nothing is dropped. The base container (`ContainerInventoryItem#func_75145_c`, run on each interaction check, not only on close) clears the player's cursor stack if the held lexicon was swapped out while the wrapper is dirty. That loses the cursor item: our rule is to return it to the player instead.
- **Entity**: `hasCustomEntity` and `createEntity` make a secure item (SecurityHelper) invulnerable and never-despawning. Plain lexicons use the default entity.
- **Icon**: registered as `thermalfoundation:` + item sub-path + `Lexicon` title-cased.

- **Screen GUI ids** (`GuiHandler`): TILE_ID 0, LEXICON_STUDY_ID 1, LEXICON_TRANSMUTE_ID 2. Both sides build the container and GUI for ids 1 and 2. Which held stack is passed into the container: the item's own stack (per constructor); reading details NOT READ.

- **Study screen** (`GuiLexiconStudy` + `ContainerLexiconStudy`)
  - Background `thermalfoundation:textures/gui/LexiconStudy.png`, PNG 256x256. Screen size 206 x 204. Title `gui.thermalfoundation.lexicon.study`, drawn centred at y 16 (colour 14531357). Vanilla title and inventory drawing are off. Info tab at offset (12, 10) with two text lines `tab.thermalfoundation.lexicon.study.0` and `.1`.
  - Slot 0 (`SlotLocked`) at (95, 33): shows the selected ore's stack. Cannot be taken from or placed into. Holds no real item.
  - Player inventory: main 3x9 and hotbar are placed at a vertical offset of 84. Horizontal origin 8 (`ContainerBase` default, not overridden here). Main slot at x = 8 + 18 × column, y = 84 + 18 × row; hotbar at y = 84 + 58 = 142, same x grid.
  - Button Prev ore `PrevOre` at (57, 31), 20x20. Button Next ore `NextOre` at (129, 31), 20x20. Both cycle through the stacks of the current ore name (container `prevOre`/`nextOre`), enabled only when there is more than one stack. Tooltips `prevEntry`, `nextEntry`, or `singleEntry` when disabled.
  - Button Set preferred `SetPreferred` at (78, 59), 20x20. Enabled when slot 0 holds a valid ore stack. Tooltip `setPreference`.
  - Button Clear preferred `ClearPreferred` at (108, 59), 20x20. Enabled when the player has a stored preference for the name. Tooltip `clearPreference`.
  - Button sprites on the same sheet: Prev and Set use column u 206, Next and Clear use u 226. Normal row v 0 (prev/next) or v 60 (set/clear), hover +20 px, pressed +40 px.
  - Search box (text field) at (42, 87), size 124x10, placeholder `info.thermalfoundation.lexicon.search` drawn centred at y 88 when empty and unfocused.
  - Ore list (list box) at (22, 104), size 162x84, border ARGB (120,120,120,0), background (0,0,0,48). Lists every ore name from the sorted list (filtered by the search text, case-insensitive). Selecting a name sends its name to the server, which loads the stored preference or the first stack.
  - Vertical slider at (184, 105), width 8, height 82, range = list count minus 8.
  - Closing the screen: returns nothing (the container has no close hook and no item moves). The base close does not drop or return the study's own slots; the only item the screen holds is the lexicon, which stays in the player's hand.
  - Shift-click in this container returns nothing (no transfer).
  - Server actions (packet byte): 0 prev stack, 1 next stack, 2 set preferred, 3 clear preferred, 4 select name (with the name as string). Server answers with synced selection indices.

- **Transmute screen** (`GuiLexiconTransmute` + `ContainerLexiconTransmute`)
  - Background `thermalfoundation:textures/gui/LexiconTransmute.png`, PNG 256x256. Screen size 206 x 204. Title `gui.thermalfoundation.lexicon.transmute` at y 16. Current target name drawn centred at y 88 in white (hidden when no name is set, which is "Unknown"). Info tab offset (12, 10), lines `.transmute.0` and `.1`.
  - Input slot (slot 0, `SlotValidated`) at (59, 61): accepts only items that have an ore-dictionary name.
  - Output slot (slot 1, `SlotRemoveOnly`) at (131, 61): players can take from it but cannot insert.
  - Target display (slot 2, `SlotLocked`) at (95, 33): shows the chosen target stack, cannot be taken or placed into.
  - Player inventory 3x9 at (23, 114), 18 px spacing. Hotbar at (23, 172). The held item's hotbar slot is view-only.
  - Button Prev ore `PrevOre` at (57, 31), 20x20. Button Next ore `NextOre` at (129, 31), 20x20. Enabled when the target ore name has more than one stack (`hasMultipleOres`).
  - Button Prev name `PrevName` at (20, 81), 20x20. Button Next name `NextName` at (166, 81), 20x20. Enabled when the input has more than one ore name (`hasMultipleNames`).
  - Button Transmute `Transmute` at (83, 59), 40x20 (sprite v 60/80/100 at u 206). Enabled when `canTransmute` is true. Tooltip localized.
  - Sprite sheet sprite positions as for the study screen (Prev u 206, Next u 226).
  - Transmute rule (`canTransmute`): slot 0 has a valid ore stack; the target (slot 2) is a valid ore stack; target differs from input in item and metadata; input and target share an ore name (`equivalentOres` is false otherwise, so the target is not offered); slot 1 is empty, or holds the same item as the target and has room.
  - Transmute action (`doTransmute`): the input count moves 1:1 to the target item. If slot 1 is empty, slot 1 gets the target item with the input count and the input empties. If it fits, it merges. If it overflows the max stack, slot 1 fills to max and the rest stays in the input slot.
  - Target choice: after an input is placed, the name list is every ore name of the input. First name and first stack are selected. Changing name or stack cycles the lists; the stack index is kept modulo the new list size when the list changes.
  - Closing: slot 0 (input) is returned to the player's inventory first; if that fails it is dropped at the player. Slot 1 (output) is not returned by this class: the inventory close hooks are empty. Read: the base container does not return it either, so the original loses slot 1's items on close. Decided (classic-bug-policy, items are never lost): slot 1 goes back to the player too, inventory first, then dropped at the player.
  - Shift-click (`func_82846_b`): from the player inventory, moves into the input slot only if it is a valid ore item. From input or output, moves into the player inventory. Other slots are not used.
  - Server actions: 0 prev stack, 1 next stack, 2 prev name, 3 next name, 4 transmute.

- **What may be transmuted** (`LexiconManager`, `cofh\thermalfoundation\util\LexiconManager.java`)
  - Config category `Lexicon` in the Thermal Foundation config: `UseWhiteList` (default true, whitelist mode when true), `GenerateDefaultList` (true), `AlwaysGenerateList` (false), `LogEntries` (false).
  - List file: `config/cofh/thermalfoundation/lexicon-whitelist.cfg` in whitelist mode, `lexicon-blacklist.cfg` in blacklist mode (path under CoFHProps.configDir).
  - Default list (written when missing, or every load if `AlwaysGenerateList`): whitelist gets every ore-dictionary name that counts as a safe ore type, except names containing `blockCloth` or `blockGlass`. Blacklist gets every name that is not a safe ore type, plus names containing `blockCloth` or `blockGlass`. Names are sorted, one per line.
  - File reading: a line with no colon adds a whole ore name to the list (for both modes). Lines with a colon (item:meta) are ignored.
  - Ore prefixes that count as "safe ore type" (`ComparableItemStackSafe.safeOreType`, CoFHCore): a name is safe when it starts with `block`, `ore`, `dust`, `ingot` or `nugget` (case-sensitive). Every other name, such as `log`, is not safe.
  - Runtime blacklist entries (exact item stacks, wildcard meta 32767 is always excluded): added by IMC messages from other mods, keys `AddLexiconBlacklistEntry` and `RemoveLexiconBlacklistEntry`, NBT compound `entry` holding the stack. Not saved to file.
  - Validity of a stack (`validOre`): not in the runtime blacklist, meta not 32767, has an ore name, and (whitelist mode) the name is in the list, or (blacklist mode) the name is not in the list.
  - Ore list for the screens (`sortedNames`): all names passing the list test that have at least one registered ore stack, sorted, built at load complete.

- **Preferred stack per name**: stored in the player's entity data, compound `cofh.Lexicon`, one key per ore name, value = the stack's NBT. Set by Set preferred (stores the stack in slot 0); cleared by Clear preferred (removes the key). Read back only when the stored stack still matches the ore name; otherwise the first stack of the ore list is used. Not per-world; per player (the data lives on the player entity; persistence across death NOT READ).

- **Pickup conversion** (`EventHandlerLexicon`, `cofh\thermalfoundation\util\EventHandlerLexicon.java`, Forge pickup event at HIGHEST priority)
  - Conditions: the picked stack is a valid ore (per `validOre`), and the player's `cofh.LexiconUpdate` stamp is no more than 20 ticks old (empowered lexicon held or worn in the last second).
  - Action: the pickup is denied. The preferred stack for its ore name (or first ore stack) is taken, with the same count.
  - If the inventory takes all of it: the world item is removed, and some achievements are granted for log, log2 and three item types (names NOT READ).
  - If the inventory takes only part, or none: the remainder stays on the ground as the original item with the remaining count.

- **Items left in the screen at close**: transmute input goes back to the player (see Transmute close). Transmute output: not returned (flagged). Study: nothing to return.

- **Integrations**
  - **Tinker's Construct plugin** (`cofh\thermalfoundation\plugins\tconstruct\TConstructPlugin.java`, `initialize`). Sends IMC messages. Smeltery fuel: fluid `pyrotheum`, temperature 4000, burn duration 240. Six materials plus one electrum. Each has `addMaterial`, `addPartCastingMaterial` (fluid `<name>.molten`), and `addMaterialItem` (the ingot, value 2). Config category `Plugins.TConstruct.Material.<Name>` holds `Id`, `Durability`, `MiningSpeed`, `HarvestLevel`, `Attack` (each read from config with the defaults below). Stats not from config are fixed.
    - Silver: id 1023, durability 80, mining 1200, harvest 2, attack 3, handle 1.3, bow speed 4.2, draw 40, mass 2.5, fragility 0.7, style AQUA, colour -2494741.
    - Lead: id 1022, durability 250, mining 900, harvest 1, attack 2, handle 1.1, stonebound 1, bow speed 2.2, draw 30, mass 6.0, fragility 0.9, style DARK_PURPLE, colour -9207641.
    - Nickel: id 1021, durability 750, mining 1100, harvest 2, attack 2, handle 1.35, reinforced 1, bow speed 4.6, draw 50, mass 3.0, fragility 0.6, style YELLOW, colour -34.
    - Platinum: id 1024, durability 1050, mining 1400, harvest 4, attack 5, handle 1.5, reinforced 2, bow speed 5.7, draw 60, mass 5.4, fragility 0.4, style AQUA, colour -9444883.
    - Invar: id 1020, durability 450, mining 700, harvest 2, attack 2, handle 1.4, reinforced 1, bow speed 4.7, draw 47, mass 3.0, fragility 0.7, style GRAY, colour -2301474.
    - Electrum: id 1025. Config `Durability`, `MiningSpeed`, `HarvestLevel`, `Attack` are read but then overwritten with fixed 90, 1700, 1 and 2. So config values are ignored for electrum (durability 90, mining 1700, harvest 1, attack 2). Handle 1.4, reinforced 1, stonebound 1, bow speed 3.7, draw 37, mass 5.0, fragility 0.7, style YELLOW, colour -1121963.
    - Mods: `mods/tconstruct`.
  - **Thaumcraft plugin** (`ThaumcraftPlugin`): sends aspects for dusts, ingots, nuggets (no lexicon code). Mods: `mods/thaumrust_4`. Lexicon: no effect.
  - **Minefactory Reloaded plugin** (`MFRPlugin`): straw recipes with flags per fluid (redstone, glowstone, ender, pyrotheum, cryotheum, aerotheum, petrotheum, coal) and ender range 16384. Lexicon: none. Mods: minefactory_reloaded (not made). Detail of recipes NOT READ.
  - **EE3 plugin** (`EE3Plugin`): pre-assigned energy values (copper 128, tin 192, nickel 1024, lead 512, silver 512, platinum 16384, mithril ingot 16384, blizz rod 1536) and three recipes: signalum dust ×4 from 3 copper dust, 1 silver dust and 1000 redstone fluid; lumium dust ×4 from 3 tin dust, 1 silver dust and 1000 glowstone fluid; enderium dust ×4 from 2 tin dust, 1 silver dust, 1 platinum dust and 1000 ender fluid. Lexicon: none. Mods: `mods/equivalent_rust_2`.
  - **IMC handler** (`IMCHandler`): the lexicon blacklist entries above. Any mod may send them; no mod in our list is known to send them (NOT READ for other mods).

### mobs

### Mobs: Blizz, Blitz, Basalz and their bolts

Source: `assets/decompiled/ThermalFoundation-[1.7.10]1.2.6-118`. Three mobs share one shape (same attack routine, same movement, same light rule) but differ in biomes, drops, living sounds, particles, bolt impact, targeting and potion effect. Nothing below is assumed to match across mobs unless the row says "same".

Entity classes: `cofh\thermalfoundation\entity\monster\EntityBlizz.java`, `EntityBlitz.java`, `EntityBasalz.java` (all extend EntityMob). Bolts: `cofh\thermalfoundation\entity\projectile\EntityBlizzBolt.java`, `EntityBlitzBolt.java`, `EntityBasalzBolt.java`, `EntityBlazeBolt.java` (all extend EntityThrowable). Renderers: `cofh\thermalfoundation\render\entity\RenderEntityBlizz.java`, `RenderEntityBlitz.java`, `RenderEntityBasalz.java`. Model: `cofh\thermalfoundation\render\model\ModelElemental.java`. Bolt icons and render registration: `cofh\thermalfoundation\core\ProxyClient.java`.

#### Mob stats

| Value | Blizz | Blitz | Basalz | Source |
|---|---|---|---|---|
| Max health | 20 (vanilla default, class does not set it) | same | same | no override; vanilla EntityMob default |
| Movement speed | 0.7 (vanilla default, class does not set it) | same | same | not set in ctor or applyEntityAttributes |
| Follow range | 16 (vanilla default); 32 in the task-less AI | same | same | vanilla default |
| Attack damage (melee) | 6.0 | 6.0 | 6.0 | `func_110147_ax` overrides the EntityMob default of 2.0 with 6.0 |
| Experience | 10 | 10 | 10 | ctor, `field_70728_aV` |
| Hitbox | NOT READ (no setSize in ctor) | same | same | ctor |
| Shadow size | 0.5 | 0.5 | 0.5 | renderer ctor, `super(ModelElemental.instance, 0.5F)` |
| Armour | NOT READ (no override) | same | same | |
| Fall damage | none (`func_70069_a` empty) | none | none | |
| Fire / water | NOT READ (no override of isInWater or fire handling) | same | same | |
| Brightness value (`func_70013_c`) | 2.0 | 2.0 | 2.0 | all three read |
| Render light (`func_70070_b`) | 15728880 (full sky and block light) | same | same | all three read |
| Synced attack flag | watcher id 16, byte 0 | same | same | `func_70088_a` |

Health, speed and follow range use the vanilla EntityMob values listed above (20, 0.7, 16). The three classes do not set them. Hitbox and armour are inherited and NOT READ here.

#### Movement (`func_70636_d`, same routine in all three, differing only in particles)

- Height offset: re-rolled every 100 ticks (`heightOffsetUpdateTime` = 100) to `0.5 + gaussian * 3.0`, server side only.
- When the target's eye is above the mob's eye plus the offset, vertical speed eases each tick: `vy += (0.3 - vy) * 0.3`.
- While airborne and falling (`vy < 0`, not on ground), vertical speed is multiplied by 0.6 each tick.
- Ambient sound: each tick a 1 in 400 chance (`nextInt(400) == 0`), position centre plus 0.5, volume `nextFloat * 0.2 + 0.1` (0.1 to 0.3), pitch `nextFloat * 0.3 + 0.4` (0.4 to 0.7).
- Ambient particles: 2 per tick, at a random point in the hitbox footprint and 0 to 0.2 of its height, zero velocity.

| Mob | Ambient particle | Ambient sound (`SOUND_AMBIENT`) |
|---|---|---|
| Blizz | `snowballpoof` | `mobBlizzAmbient` (`mob/blizz/ambient`) |
| Blitz | `cloud` | `mobBlitzAmbient` (`mob/blitz/ambient`) |
| Basalz | `townaura` | `mobBasalzAmbient` (`mob/basalz/ambient`) |

`SOUND_AMBIENT_FREQUENCY` is 400 in all three.

#### Sounds

| Event | Blizz | Blitz | Basalz |
|---|---|---|---|
| Living (idle) | random of 3: `mobBlizzBreathe0/1/2` | random of 3: `mobBlitzBreathe0/1/2` | random of 2: `mobBasalzBreathe0/1` |
| Attack (ranged shot) | `mobBlizzAttack`, volume 2.0, pitch `(r1 - r2) * 0.2 + 1.0` (0.8 to 1.2) | `mobBlitzAttack`, same | `mobBasalzAttack`, same |
| Hurt | `mob.blaze.hit` | `mob.blaze.hit` | `mob.blaze.hit` |
| Death | `mob.blaze.death` | `mob.blaze.death` | `mob.blaze.death` |

Sound names are defined in `assets/thermalfoundation/sounds.json`. Idle-sound interval: the mob base class (vanilla), NOT READ here.

#### Attack pattern (`func_70785_a`, identical in all three; read in Blitz and Basalz, Blizz by earlier pass)

The second argument is the plain distance to the target in blocks (1.7.10 passes the distance itself, not its square): melee under 2 blocks, shooting under 30 blocks.

- Melee: if the attack cooldown is 0 or less, the argument is below 2.0 (2 blocks), and the target's box overlaps the mob's box vertically: cooldown set to 20 ticks, `attackEntityAsMob` (6.0 damage).
- Ranged: if the argument is below 30.0 (30 blocks) and the cooldown is 0, the mob advances its volley counter `firingState`:
  - state 1: cooldown 60, attack mode on, no bolt.
  - states 2 to 4: cooldown 6, bolt fired (3 bolts in total).
  - state 5: cooldown 80, `firingState` back to 0, attack mode off, no bolt.
- Each bolt spawns at the mob's X and Z, Y = mob Y + height / 2 + 0.5. Attack sound plays at the same moment.
- The body turns to face the target: yaw `atan2(dz, dx) * 180 / PI - 90`. Pitch is not changed.

| Value | Blizz | Blitz | Basalz |
|---|---|---|---|
| Melee range | argument < 2.0 and vertical overlap | same | same |
| Melee cooldown | 20 ticks | 20 | 20 |
| Melee damage | 6.0 | 6.0 | 6.0 |
| Ranged range | argument < 30.0 | same | same |
| Shots per volley | 3 | 3 | 3 |
| Cooldown after first entry | 60 | 60 | 60 |
| Cooldown between bolts | 6 | 6 | 6 |
| Cooldown after last bolt | 80 | 80 | 80 |
| Bolt spawn height | mob Y + height / 2 + 0.5 | same | same |

#### Targeting (`func_70782_k`)

Blizz, Blitz and Basalz share the same `func_70782_k`: the nearest player within 16 blocks (`func_72856_b`, 16.0) that the mob can see (`func_70685_l`). If none qualifies, `getClosestVictim(16.0)`.

`getClosestVictim(range)` differs per mob. It builds a cube of half-size `range` (16 blocks) around the mob and keeps entities of one class (`EntitySelectorInRangeByType`, which applies the range; its exact check is NOT READ):

| Mob | Class searched | Choice |
|---|---|---|
| Blizz | `EntityBlaze` | a blaze is always preferred over a closer non-blaze; among blazes (or among non-blazes if no blaze) the smallest squared distance wins |
| Blitz | `EntityVillager` | nearest villager by squared distance |
| Basalz | `EntityVillager` | nearest villager by squared distance |

So a Blizz with no visible player attacks a blaze within 16 blocks first; a Blitz or Basalz with no visible player attacks a villager within 16 blocks. Blizz's case is read in full.

#### Drops (`func_70628_a`, on death when killed by a player or recently hit; looting level `var2`)

| Mob | Drop 1 | Drop 2 | Count rule |
|---|---|---|---|
| Blizz | `Items.snowball` (vanilla item; corrected from blaze powder) | `TFItems.rodBlizz` | drop 1: `nextInt(4 + L)` (0 to 3 + L); drop 2: `nextInt(2 + L)` (0 to 1 + L) |
| Blitz | `TFItems.dustNiter` | `TFItems.rodBlitz` | both `nextInt(2 + L)` (0 to 1 + L) |
| Basalz | `TFItems.dustObsidian` | `TFItems.rodBasalz` | both `nextInt(2 + L)` (0 to 1 + L) |

Each count is rolled separately and each item is spawned once per count (`func_70099_a`, no spread). Drop routine read in an earlier pass; not re-read in this pass.

#### Spawning (`initialize`)

| Value | Blizz | Blitz | Basalz |
|---|---|---|---|
| Creature type | monster | monster | monster |
| Biome types included | COLD and SNOWY (read) | PLAINS (NOT READ) and SANDY (read) | MOUNTAIN (NOT READ) and WASTELAND (read) |
| Biome types removed | END | END | END |
| Weight | 10 | 10 | 10 |
| Group size | 1 to 4 | 1 to 4 | 1 to 4 |
| Global egg colours (`registerGlobalEntityID`) | 14744575 / 7071487 | 15792383 / 16773077 | 6316128 / 11774883 |
| Global ID source | `EntityRegistry.findGlobalUniqueEntityId()` | same | same |
| Mod-specific fallback | `registerModEntity`, tracking 64, update 1, velocity true; no egg | same | same |

Blizz's `initialize`: if `enable` and `useGlobalId`, it takes a global ID and registers it with the egg colours. On failure it logs an error and falls back to a mod-specific ID from `CoreUtils.getEntityId()`, with no spawn egg. Blitz and Basalz follow the same structure (their `addSpawn` calls read).

Light rule (`func_70814_o`, identical in all three): with `restrictLightLevel` off, the spawn always passes. With it on, the spawn fails if the sky light is greater than `nextInt(32)`; otherwise it passes if the block light (with the thundering value forced to 10 when it rains) is at most `nextInt(spawnLightLevel)`. With `spawnLightLevel` 8, the block-light check is `<= nextInt(8)`.

Config (static block, read in Blizz and Blitz; Basalz partly):

| Key | Category | Default | Clamp | Blizz | Blitz |
|---|---|---|---|---|---|
| `Enable` | `Mob.Blizz` (Blizz only) | true | none | read | category NOT READ |
| `UseGlobalId` | `Mob.Blizz` (Blizz only) | true | none | read; false removes the spawn egg | NOT READ |
| `Light.Limit` | `Mob.Blizz.Spawn` | true | none | read | read (`Mob.Blitz.Spawn` category read at Blitz line 311 area; exact string NOT READ) |
| `Light.Level` | `Mob.Blizz.Spawn` | 8 | 0 to 15 | read | read |
| `MinGroupSize` | `Mob.Blizz.Spawn` | 1 | 1 to 10 | read | read |
| `MaxGroupSize` | `Mob.Blizz.Spawn` | 4 | `spawnMin` to 24 | read | read |
| `SpawnWeight` | `Mob.Blizz.Spawn` | 10 | none | read | read |

Basalz: `Light.Limit` and `SpawnWeight` read; other keys NOT READ. Config reader for Blitz `Light.Limit` lives in Blitz's static block (line 311); category string for Blitz and Basalz NOT READ.

Entity id: `entityId` starts at -1, set in `initialize`.

#### Bolts (EntityThrowable projectiles)

All four bolts: `initialize` registers the bolt with `registerModEntity` (tracking 64, update 1, velocity true, id from `CoreUtils.getEntityId`) under the names `blizzBolt`, `blitzBolt`, `basalzBolt`, `blazeBolt`. Gravity `func_70185_h` is 0.005 in all four (the vanilla EntityThrowable default is 0.03 and is overridden here). Light (`func_70070_b`) is 15728880 (full bright) in all four. Each bolt has three constructors (`World`, `World, EntityLivingBase`, `World, x, y, z`) that call the throwable base directly. Launch velocity, speed and spread are inherited from the vanilla EntityThrowable (launch speed 1.5, inaccuracy 1 as the base default) and are not set here. `accelMultiplier` (0.2, Blizz bolt only) is a public static field with no use in the Blizz bolt class; its use: NOT READ elsewhere.

Hit handling: each bolt's damage source is a nested static `DamageSource...` (extends `EntityDamageSource`) with `causeDamage(bolt, thrower)` returning an `EntityDamageSourceIndirect`. The damage source names (death-message keys) are:

| Bolt | Damage source name |
|---|---|
| Blizz | `blizz` |
| Blitz | `blitz` |
| Basalz | `basalz` |
| Blaze | `blaze` |

On any hit (mob or block) the bolt plays its 8 impact particles and removes itself (`func_70106_y`). Server side only (`ServerHelper.isServerWorld`).

| Bolt | Hit same mob type | Hit any other living or entity | Hit a block | Impact particles (8 each) |
|---|---|---|---|---|
| Blizz | 0 damage, no effect | 8.0 damage if the target is wet (`func_70045_F`), else 5.0; effect only if the damage was dealt and the target is living | places a snow layer (`Blocks.snow_layer`) in the air block in front of the hit face, only if the block below it is solid on top | `snowballpoof` |
| Blitz | 0 damage, no effect | 5.0 damage; effect only if dealt and living | no block change | `cloud` |
| Basalz | 0 damage, no effect | 5.0 damage; effect only if dealt and living | no block change | `explode` |
| Blaze | 0 damage if the target is a Blitz (only that type is immune) | 5.0 damage; sets the target on fire for 5 seconds (`func_70015_d(5)`) if dealt and living | no block change | `cloud` |

Blaze bolt: the only immunity is Blitz (not Blizz or Basalz). The blaze bolt has no potion effect and no snow layer. Who fires the blaze bolt: NOT READ (no spawn site in the Blizz, Blitz or Basalz classes; the bolt's launcher is outside the files read here). Its render icon is the `DustBlaze` icon (ProxyClient).

#### Potion effects on bolt hit

| Bolt | Constructor | Potion field (vanilla `Potion` static) | Effect | Duration | Amplifier | Curative items | Effect id |
|---|---|---|---|---|---|---|---|
| Blizz | `PotionEffectBlizz(100, 2)` | `Potion.field_76421_d` | slowness (field `76421_d` per Facts) | 100 ticks | 2 (level 3) | cleared | the field's `id`, NOT READ (vanilla value not in jar) |
| Blitz | `PotionEffectBlitz(100, 2)` | `Potion.field_76431_k` | nausea (field `76431_k`) | 100 ticks | 2 (level 3) | cleared | NOT READ |
| Basalz | `PotionEffectBasalz(100, 2)` | `Potion.field_76437_t` | weakness (field `76437_t`) | 100 ticks | 2 (level 3) | cleared | NOT READ |

The effect applies on the hit only if the damage was dealt and the target is living. The effect is a new `PotionEffect` copy each hit, applied with `func_70690_d`. The `Potion` class is vanilla and not in this jar; the numeric ids are NOT READ.

#### Model and textures

`ModelElemental` (shared by all three renderers, `ModelElemental.instance`):

- 12 rods: each a box of 2 x 8 x 2 pixels, texture offset (0, 16). Rod centres are set each frame from the entity's age and (for rods 0 to 3) a 9 pixel radius at height -2 ± cos; rods 4 to 7 use a 7 pixel radius at height +2 ± cos; rods 8 to 11 use a 5 pixel radius at height 11 ± cos (motion formulas in `func_78087_a`).
- 1 head: box 8 x 8 x 8 pixels, origin (-4, -4, -4), texture offset (0, 0). Head yaw and pitch follow the mob's head rotation.

Texture sheets (PNG headers read from `assets/agrarian/mods/ThermalFoundation-[1.7.10]1.2.6-118.jar`):

| Mob | Texture path (in the mod) | Pixel size |
|---|---|---|
| Blizz | `assets/thermalfoundation/textures/entity/Blizz.png` (`thermalfoundation:textures/entity/Blizz.png`) | 64 x 32 |
| Blizz, Christmas (HolidayHelper) | `assets/thermalfoundation/textures/entity/xmas/Blizz.png` | 64 x 32 |
| Blitz | `assets/thermalfoundation/textures/entity/Blitz.png` | 64 x 32 |
| Basalz | `assets/thermalfoundation/textures/entity/Basalz.png` | 64 x 32 |

Only Blizz has a Christmas variant in code. Blitz and Basalz always use their normal sheet.

Bolt sprites (inventory icons through `RenderEntityAsIcon` in `ProxyClient`): Blaze bolt uses `IconRegistry.getIcon("DustBlaze")`; Blizz, Blitz and Basalz bolts use `TFItems.itemMaterial` metadata of `dustBlizz`, `dustBlitz`, `dustBasalz`. The bolt icons are those item sprites; their sprite files are the drop-dust strips below. Pixel sizes for `DustBlaze` NOT READ.

Item sprites for drops (for reference): `RodBlizz.png` 16 x 16, `RodBlitz.png` 16 x 16, `RodBasalz.png` 16 x 16, `DustBlizz.png` / `DustBlitz.png` / `DustBasalz.png` 16 x 176 (animated strips).

Renderers: all three extend `RenderLiving` with `ModelElemental` and shadow size 0.5; each registers itself with `RenderingRegistry.registerEntityRenderingHandler` in a static block. `ProxyClient` calls each renderer's `initialize` on client load (lines 80 to 82).

#### Corrections to the earlier pass (mobs_lexicon.md, not edited)

- Blitz and Basalz are not Blizz copies: different drops, sounds (Basalz has 2 idle sounds), particles (`cloud`, `townaura` for the mob; `cloud`, `explode` for bolts), bolt rules (no wet bonus, no snow layer), potion effects (nausea and weakness, not slowness), and targeting (villagers, not blazes).
- Melee threshold 2 blocks, shooting threshold 30 blocks (plain distances).
- Blizz melee damage, ranged shot count, cooldowns and bolt spawn height: confirmed.
- Melee cooldown 20, ranged cooldowns 60/6/80: confirmed.
- Blitz and Basalz have no fall damage (`func_70069_a` empty), as Blizz.
- Bolt gravity 0.005 (not the vanilla throwable 0.03) in all four bolts.
- Blitz and Basalz have full-bright render light and brightness 2.0 (read).

#### Open (NOT READ)

- Hitbox, armour, fire and water behaviour: inherited, values not read from this jar.
- Potion effect ids (the `.id` of `Potion` fields 76421_d, 76431_k, 76437_t): not read.
- Bolt `accelMultiplier` (0.2): no use found in the Blizz bolt class; uses elsewhere NOT READ.
- Blaze bolt launcher (what fires it): NOT READ.
- `EntitySelectorInRangeByType` range check body: NOT READ.
- Config category strings for Blitz and Basalz (`Enable`, `UseGlobalId`, `Light.Limit` category): NOT READ beyond the keys above.
- Biome types PLAINS (Blitz) and MOUNTAIN (Basalz): NOT READ.
- Idle-sound interval and the base mob's living-sound logic: vanilla, NOT READ.
- Bolt sprite sheets and `DustBlaze` size: NOT READ.
- Blizz, Blitz and Basalz drop routine (`func_70628_a`): read in an earlier pass; not re-read here.
- Launch speed, spread and gravity of the throwable base as applied here: vanilla EntityThrowable values (speed 1.5, inaccuracy 1, gravity 0.03) apply only where the bolt class does not override; gravity is overridden to 0.005.

### recipes

# thermal_foundation recipes

Source: `TFItems.postInit` (ThermalFoundation 1.2.6-118, lines 231-324), `ItemHelper` helpers in CoFHCore 3.1.4-329, `FurnaceFuelHandler` call in `TFItems` (line 196), `TFProps.dustPyrotheumFuel = 24000`.

Vanilla field settlement (by use in both archives):
- `Items.field_151045_i` = diamond (BloodMagic altar and potion uses; Forestry uses).
- `Items.field_151122_aG` = book (Forestry catalogue and worktable uses).
- `Items.field_151065_br` = blaze powder (BloodMagic, Forestry factory uses).
- `Items.field_151126_ay` = snowball (Forestry and BloodMagic uses).
- `Items.field_151119_aD` = clay ball (Forestry crate registry names it "cratedClay").

Ore-dictionary names are written as c: tags. `sand` is the vanilla sand block item (minecraft:sand). `bucketRedstone`, `bucketGlowstone`, `bucketEnder` are Thermal fluid buckets (c:buckets/...).

## Shaped

| Result | Count | Pattern | Ingredients |
|---|---|---|---|
| lexicon (TFItems.lexicon) | 1 | ` D ` / `GBI` / ` R ` | D diamond, G c:ingots/gold, B book, I c:ingots/iron, R c:dusts/redstone |

## Shapeless

| Result | Count | Ingredients |
|---|---|---|
| pyrotheum dust | 2 | c:dusts/coal, c:dusts/sulfur, c:dusts/redstone, blaze powder |
| cryotheum dust | 2 | snowball, c:dusts/saltpeter, c:dusts/redstone, c:dusts/blizz |
| aerotheum dust | 2 | sand, c:dusts/saltpeter, c:dusts/redstone, c:dusts/blitz |
| petrotheum dust | 2 | clay ball, c:dusts/obsidian, c:dusts/redstone, c:dusts/basalz |
| blizz dust | 2 | c:rods/blizz |
| blitz dust | 2 | c:rods/blitz |
| basalz dust | 2 | c:rods/basalz |
| electrum dust | 2 | c:dusts/gold, c:dusts/silver |
| invar dust | 3 | c:dusts/iron, c:dusts/iron, c:dusts/nickel |
| bronze dust | 4 | c:dusts/copper x3, c:dusts/tin |
| signalum dust | 4 | c:dusts/copper x3, c:dusts/silver, c:buckets/redstone |
| lumium dust | 4 | c:dusts/tin x3, c:dusts/silver, c:buckets/glowstone |
| enderium dust | 4 | c:dusts/tin x2, c:dusts/silver, c:dusts/platinum, c:buckets/ender |

Two-way storage (ingot and nugget, shapeless), for iron, copper, tin, silver, lead, nickel, platinum, mithril, electrum, invar, bronze, signalum, lumium, enderium:
- c:ingots/<metal> (1) gives 9 c:nuggets/<metal>.
- 9 c:nuggets/<metal> give 1 c:ingots/<metal>.

Reverse storage (block to ingots, shapeless), for copper, tin, silver, lead, nickel, platinum, mithril, electrum, invar, bronze, signalum, lumium, enderium:
- c:blocks/<metal> (1) gives 9 c:ingots/<metal>.

Gears, shaped (3x3, result 1 gear). Pattern ` X ` / `XIX` / ` X ` with X = c:ingots/<metal> and I = c:ingots/iron. Applies to iron, gold, copper, tin, silver, lead, nickel, platinum, mithril, electrum, invar, bronze, signalum, lumium, enderium.
- Crafter slot layout used by the scenarios: X in slots 1, 3, 5, 7; I in slot 4.

## Smelting (furnace, 0.0 xp)

| Input | Output |
|---|---|
| dust iron | iron ingot (vanilla) |
| dust gold | gold ingot (vanilla) |
| dust copper | copper ingot |
| dust tin | tin ingot |
| dust silver | silver ingot |
| dust lead | lead ingot |
| dust nickel | nickel ingot |
| dust platinum | platinum ingot |
| dust mithril | mithril ingot |
| dust electrum | electrum ingot |
| dust invar | invar ingot |
| dust bronze | bronze ingot |
| dust signalum | signalum ingot |
| dust lumium | lumium ingot |

Enderium dust has no smelting recipe.

## Fuel

- Pyrotheum dust is furnace fuel: 24000 ticks (`FurnaceFuelHandler.registerFuel(dustPyrotheum, 24000)`).

## Dye

- coal dust and charcoal dust are registered as dyeBlack; sulfur dust as dyeYellow (OreDictionary, no recipe).

### tools

### Tools, bows, rods, shears, armour: behaviour and recipe shapes

Source: `assets/decompiled/CoFHCore-[1.7.10]3.1.4-329` (`cofh/core/item/tool/*`, `cofh/core/item/ItemArmorAdv`, `cofh/core/item/ItemBucket`, `cofh/lib/util/helpers/ItemHelper`), `assets/decompiled/ThermalFoundation-[1.7.10]1.2.6-118` (`Equipment`, `TFProps`). Vanilla base-class values not in either decompile are marked NOT READ.

Note: Thermal Foundation 1.2.6 registers no hammer. `ItemHammerAdv` exists only in CoFHCore and is not used by any TF item.

#### Sickle (`ItemSickleAdv`, per metal and per vanilla set)

- Constructor: tool class `sickle`; four effective materials and two effective blocks (vanilla fields `field_150321_G`, `field_150395_bd`; names NOT READ). Radius 3 (default; `Equipment.createTools` never calls `setRadius`).
- Trigger: `onBlockStartBreak`, the start of a break on any block.
- Target not harvestable (`canHarvestBlock`: speed above 1 only if the block's material or block is in the effective sets): no break, 1 durability lost (not in creative), break cancelled.
- Harvestable: break-effect event at the block, then every block in a 7x7 square at the same Y (x and z within ±3, the centre included). Each one goes through `ItemToolAdv#harvestBlock`.
- `harvestBlock` skips air. It needs the block's harvest tool in the tool's classes or `canHarvestBlock`, then `ForgeHooks.canHarvestBlock` (harvest level, NOT READ in detail). Players fire a break event; a cancelled event skips that block. Creative removes without drops; survival drops as `removedByPlayer(harvest=true)` and drops the block's XP.
- Durability: 1 per click if any block broke (not per block); creative exempt.
- No hardness ratio on the sickle.

#### Hammer (`ItemHammerAdv`, CoFHCore only, unused by TF)

- Constructor: tool classes `pickaxe` and `hammer`; effective blocks = vanilla pickaxe set; seven effective materials (names NOT READ).
- Trigger: `onBlockStartBreak`. Target not harvestable: 1 durability lost, no break. Otherwise centre strength via `ForgeHooks.blockStrength`; a zero strength does nothing and returns true with no durability.
- Area: the 3x3 square in the plane perpendicular to the clicked face, centred on the block. Up/down faces: x and z ±1 at the block's Y. North/south: x and y ±1 at the block's Z. East/west: y and z ±1 at the block's X.
- Each neighbour breaks only if its strength is above 0 and `centre / neighbour <= 10` (neighbour at least a tenth of the centre's hardness). Each goes through `harvestBlock`.
- Durability: 1 per click if any block broke (survival).

#### Bow (`ItemBowAdv`, per metal and vanilla set)

- Draw time: vanilla `ItemBow` max use duration, NOT READ (not overridden in CoFHCore).
- Power: `t` = ticks drawn; `p = t / 20`; `v = (p^2 + 2p) / 3`, capped at 1. Below 0.1: no arrow fired.
- Arrow speed: `v * arrowSpeedMultiplier`. Equipment sets 2.0 for every metal.
- Arrow damage: vanilla arrow base damage (NOT READ) times `arrowDamageMultiplier`, which Equipment sets to `1 + D / 8` (D = attack damage). Full draw (`v == 1`) sets the critical flag.
- Per-metal arrow damage: Copper 1.09375; Tin 1.125; Silver 1.1875; Lead 1.125; Nickel 1.3125; Electrum 1.0625; Invar 1.375; Bronze 1.25; Platinum 1.5.
- Enchants: Power adds `0.5 * level + 0.5`; Punch sets knockback; Flame sets fire for 100 ticks; Multishot (CoFH enchant) fires extra arrows at speed `1.5 * v * speed` with inaccuracy 3.0.
- No arrow in inventory and no Infinity and not creative: nothing happens. Otherwise one arrow is consumed (none with Infinity or creative).
- Durability: 1 per shot (not creative).
- Vanilla set arrow damage: the items.md figures (stone 1.0, iron 2.0, diamond 3.0, gold 0.0 as attack damage) are unverified; `VanillaEquipment` values NOT READ in this pass.

#### Fishing rod (`ItemFishingRodAdv`)

- Right-click with a hook out: retract. Durability cost = the hook's return value (NOT READ, `EntityCoFHFishHook`).
- Right-click with no hook: cast a hook with the rod's luck and speed modifiers, sound `random.bow` at pitch `0.4 / (rand * 0.4 + 0.8)`, volume 0.5.
- Luck = `harvest / 2` (integer). Speed = `(int)(attack speed / 5)`. Set in `Equipment` lines 124-125 and 208 (`setLuckModifier`, `setSpeedModifier`).

| Metal | Harvest | Luck | Speed value | Speed |
|---|---|---|---|---|
| Copper | 1 | 0 | 4.0 | 0 |
| Tin | 1 | 0 | 4.5 | 0 |
| Silver | 2 | 1 | 6.0 | 1 |
| Lead | 1 | 0 | 5.0 | 1 |
| Nickel | 2 | 1 | 6.5 | 1 |
| Electrum | 0 | 0 | 14.0 | 2 |
| Invar | 2 | 1 | 7.0 | 1 |
| Bronze | 2 | 1 | 6.0 | 1 |
| Platinum | 4 | 2 | 9.0 | 1 |

Vanilla-set rods (stone, diamond, gold, wood): values NOT READ.

#### Shears (`ItemShearsAdv`)

- Adds repair, creative visibility and the repair check only. Breaking and shearing are vanilla `ItemShears` (NOT READ). Durability: vanilla (NOT READ).
- Iron shears: TF registers none; uses vanilla `Items.shears`.

#### Repair

- Every TF tool and armour piece uses `setRepairIngot("ingot<Metal>")` (ore-dict name). The repair check is `func_82789_a` on the item classes, body NOT READ.

#### Armour (`ItemArmorAdv`)

- Two texture layers (`<Metal>_1.png`, `_2.png`), a repair ingot, and an attribute multimap (`putAttribute`).
- Lead: `generic.knockbackResistance` +0.25 (add) and `generic.movementSpeed` -0.15 (multiply total) on each piece.
- Platinum: as items.md (knockback +0.2 helmet, +0.25 chest, +0.25 legs, +0.2 boots; movement -0.08); not re-checked in this pass.
- Armour durability and defence: vanilla formulas from the material (NOT READ in this decompile; items.md factors stand).

#### Disabled equipment

- `enableTools[i] = config(Equipment.<Metal>.Tools.<name>, default true) & !TFProps.disableAllTools`; armour likewise with `disableAllArmor`.
- Items are always registered. The recipe is added only when enabled (`postInitv`, lines 261+).
- Creative visibility: `enabled | showDisabledEquipment`.
- Behaviour of a disabled item found in the world: NOT READ.

#### TFProps defaults (read)

- `disableAllTools` false; `disableAllArmor` false; `showDisabledEquipment` **true** (items.md said false: corrected); `dustPyrotheumFuel` 24000; `dropSulfurFireImmune` true; `iconBlazePowder` true; `renderStarfieldCage` false.

#### Recipe shapes (CoFHCore `ItemHelper`)

- Gear, 2-argument form `addGearRecipe(out, ingotOre)`: `" X "`, `"XIX"`, `" X "`; X = `ingot<Metal>` ore name, I = `ingotIron` ore name. The overload each TF gear uses: NOT READ (items.md assumes 2-argument).
- Two-way storage, `addTwoWayStorageRecipe(outBlock, ingotOre, outIngot, nuggetOre)` (shapeless):
  - 9 ingots to 1 block; 1 block to 9 ingots.
  - 9 nuggets to 1 ingot; 1 ingot to 9 nuggets.
  - Which overload TF calls for nuggets: NOT READ.
- Ore-dict variants (`String` argument) accept any ore-dict entry: `addStorageRecipe(out, String)`, `addReverseStorageRecipe(out, String)`, `addTwoWayStorageRecipe(out, String, out2, String)`, `addGearRecipe(out, String, *)`. `ItemStack`-only variants accept exact items only.
- Tool shapes: as items.md (sword, shovel, pickaxe, axe, hoe, shears, fishing rod, sickle, bow, helmet, chest, legs, boots). Ore-dict used for `I`, `S` as `stickWood`, `#` string.

#### Unnamed recipe fields

- Lexicon book: `Items` field `field_151122_aG` (SRG). Its MCP name NOT READ.
- Petrotheum dust (output 2): the four inputs are one vanilla item `field_151119_aD` (name NOT READ), obsidian dust, redstone, and basalz dust. The petrotheum dust is the output, not an input.

#### Rustpansion parity (thermal_rustpansion/hooks/src)

- Metal bow arrow damage `1 + D/8`: `glue/bows.rs:METALS` (table), `glue/bows.rs:joined` (applies base damage). Share as: CoFH bow damage multiplier.
- Vanilla arrow base (2.0 as const): `glue/bows.rs:ARROW_DAMAGE`. Shareable with the bow.
- Metal shears loot (vanilla loot from metal shears): `glue/bows.rs:sheared`. Vanilla shears id: `glue/bows.rs:VANILLA_SHEARS`.
- Shears ability gate: `glue/bows.rs:Acts::can_perform_action`.
- Sickle 7x7 harvest, hammer 3x3 harvest, fishing rod luck and speed, bow draw, multishot, Power/Punch/Flame: NOT PRESENT in `thermal_rustpansion/hooks/src` (its bows.rs header says metal shears and rods do vanilla's). Builder must implement in `crates/rekkit_hooks` or the mod.
- Armour knockback and movement weight (lead, platinum): NOT PRESENT (no match in grep).

#### Settled from source (tf-gaps-105)

- Vanilla-set tools use the vanilla tool materials (vanilla values, not in the decompile): Wood durability 59, harvest 0, efficiency 2.0, damage 0, enchantability 15; Stone 131, 1, 4.0, 1, 5; Iron 250, 2, 6.0, 2, 14; Diamond 1561, 3, 8.0, 3, 10; Gold 32, 0, 12.0, 0, 22 (vanilla).
- Vanilla-set bow arrow damage multiplier `1 + damage/8`: Wood 1.0, Stone 1.125, Iron 1.25, Diamond 1.375, Gold 1.0. Arrow speed stays at the enum default 1.0 for vanilla sets (not 2.0 as metals).
- Vanilla-set rods: Wood uses the vanilla rod (no TF rod). Stone, Iron, Diamond, Gold get a TF rod: Stone luck 0 speed 0; Iron luck 1 speed 1; Diamond luck 1 speed 1; Gold luck 0 speed 2 (luck = harvest/2, speed = efficiency/5).
- Vanilla-set shears: Wood, Stone, Diamond, Gold get the TF shears; Iron uses the vanilla shears. Bows: Wood uses the vanilla bow; the others get the TF bow. Sickle: all five get the TF sickle with the vanilla tool material.
- Vanilla-set ore names: Wood `plankWood`, Stone `cobblestone`, Iron `ingotIron`, Diamond `gemDiamond`, Gold `ingotGold` (repair ingot).
- Armour durability: not in the decompile, vanilla formulas (unchanged).
- Sickle attack damage and durability per material: sickle uses the material durability (vanilla); its attack damage base class is not read.

#### Open questions (defaults chosen)

- Equipment.postInitv calls for gear overloads and vanilla-set numbers: NOT READ; default: items.md figures.
- The Lexicon book and petrotheum vanilla item names: NOT READ; identify with the mapping before coding.
- Hammer is not an item in TF 1.2.6: default: do not port it as an item; keep the class-level rule for reference only.
<!-- parts:end -->

- Harvest level on sickles, shears, bows, fishing rods, hoes, swords, axes and shovels is left out of the outline: none of these tools mines a tier-gated block here or in vanilla, so no player can see the level.
