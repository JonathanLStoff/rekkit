# Forestry part: core_items (items of the core registry, and their recipes)

Source: assets/decompiled/forestry_1.7.10-4.2.16.64 (NEW). Read: ItemRegistryCore, ItemForestry, ItemForestryTool, ItemAssemblyKit, ItemWrench, ItemScoop (not ours), ItemCraftingMaterial, ItemPipette, ItemArmorNaturalist, ItemElectronTube and EnumElectronTube, ItemOverlay, ItemFruit, ItemForestryFood, ItemForestryBonemeal, ItemCrated (not ours), PluginCore.FuelHandler. Not read: ItemResearchNote (outside the core items list) and the vial catalyst's use (no registration found in ItemRegistryCore). Numbers are from the Java read; the stack size default is the vanilla Item default of 64 where no setter is called.

Excluded here (other slices): circuit boards, soldering iron (core_blocks / workbenches), fluid containers (cans, buckets, wax capsules, refractory capsules), and the bee, butterfly and tree items.

Shared: tin and bronze ingots and the gears are the rekkit_core materials (`c:` tags); the fruits are also in the trees part (tree grafting and fruit drops live there).

### core_items: plain items

Plain items: content comes from gen_core_items.py, contracts from gen_contracts_core_items.py and _b. Stack 64, no durability, no use of their own in the Java read (ItemForestry is a bare Item with a creative tab):

- Compost (fertilizer_bio), apatite, tin ingot, bronze ingot, carton, broken bronze pickaxe and shovel (remnants), sturdy, hardened and impregnated casings, bronze, copper and tin gears, ash, mulch, iodine capsule, phosphor, impregnated stick, wood pulp, beeswax, refractory wax, mouldy wheat, decaying wheat.
- Registry names differ from ids: sturdyMachine, hardenedMachine, oakStick (impregnated stick), chipsets not here, craftingMaterial, thermionicTubes, fruits.
- Research note (ItemResearchNote) and catalyst vial: not read; follow-up.

### core_items: electron tubes

ItemElectronTube extends ItemOverlay: 13 metas (EnumElectronTube, in order copper, tin, bronze, iron, gold, diamond, obsidian, blaze, rubber, emerald, apatite, lapis, ender; blaze and ender have a secondary colour). Stack 64, not damageable (ItemOverlay isDamageable false). Tooltip (func_77624_a): lists the circuit layouts the tube solders (shift for detail) or the no-effect text. Creative list hides overlays marked secret. Solder effects: emerald is machine.upgrade speed 1, blaze speed 2, gold efficiency 1 (the solder table in core_items: recipes solder).

### core_items: crafting materials

ItemCraftingMaterial, 7 metas, not damageable, no repair, stack 64, subtypes: 0 pulsating dust, 1 pulsating mesh, 2 silk wisp, 3 woven silk, 4 dissipation charge, 5 ice shard, 6 scented paneling. Use is ingredient only (see recipes). Carpenter mesh row (100 time, pulsating dust x5) outputs an ender pearl as read; the mesh item id is 1. Mismatch noted in follow-ups.

### core_items: wrench

ItemWrench (harvest level "wrench" 0). Right-click (onItemUseFirst) calls the clicked block's rotateBlock with the clicked side; on success the player swings and the result is the server side only. canWrench returns true; wrenchUsed is empty. Stack 64.

### core_items: pipette

ItemPipette: stack 1 (setMaxStackSize 1), full 3D, shares NBT (getShareTag). Capacity 1000 mB (getCapacity). fill: an empty pipette takes up to 1000 mB of any fluid; a filled one refuses a different fluid and takes up to the space left; with doFill the NBT is written and damage set to 1. drain: gives up to maxDrain of the stored fluid; at 0 remaining, NBT cleared and damage set to 0. Tooltip shows the contents (PipetteContents.addTooltip). canPipette: true while not full.

### core_items: survivalist tools

- Bronze pickaxe and bronze shovel (ItemForestryTool): max durability 200, stack 1, dig speed 6.0 on tool-effective blocks (ForgeHooks.isToolEffective), else the vanilla speed; harvest level pickaxe 3 and shovel 3. Each block broken with hardness above 0 costs 1 durability (func_150894_a). Canharvest by ForgeHooks.canToolHarvestBlock. On break (PlayerDestroyItemEvent) the remnant (broken bronze pickaxe or shovel) drops at the player.
- Pickaxe kit and shovel kit (ItemAssemblyKit): stack 24, no durability. Right-click consumes one kit and drops a bronze pickaxe or shovel as an item entity at the player (server side). Recipes in core_items: recipes crafting and carpenter.
- Broken forms: plain items (see plain items).
- ItemScoop (apiculture tab, durability 10, dig speed 4.0) is the bees part's, not here.

### core_items: spectacles

ItemArmorNaturalist (registry naturalistHelmet): ArmorMaterial CLOTH, armour value 0, helmet slot (slot 0), max durability 100, stack 1, not repairable (func_82816_b_ false), colour render fixed white texture naturalist_armor_1. canSeePollination returns true only in the helmet slot (slot 0): the bees part reads it for pollination visibility.

### core_items: fertilizer compound

ItemForestryBonemeal (registry fertilizerCompound): on use (func_77648_a) calls ItemDye.applyBonemeal on the block; on success, on the server side plays effect 2005 at the block; consumes one (the vanilla bonemeal path). Otherwise falls back to the super use. Stack 64. Compost (fertilizer_bio) is not a bonemeal item: it is a fermenter fuel and a humus recipe ingredient.

### core_items: peat fuel

PluginCore.FuelHandler (furnace fuel, NEW): peat burns 2000 ticks; bituminous peat burns 4200 ticks; other items 0. Peat smelts to ash (core recipes). Bituminous peat is a crafting output (bees recipes, dust ash, peat, propolis, shaped). Both stack 64.

### core_items: fruits

ItemFruit extends ItemForestryFood (food heal 1, saturation 0.2, eat action): 7 metas (EnumFruit: cherry, walnut, chestnut, lemon, plum, dates, papaya), not damageable, stack 64, subtypes. Ore dictionary: cropCherry, cropWalnut, cropChestnut, cropLemon, cropPlum, cropDate, cropPapaya (EnumFruit.oreDict). Icons fruits/<name>.

### core_items: recipes crafting

Source map_core.md "Core recipes" (casings, gears, tools, kits, spectacles, wrench, compost, fertilizer, humus, bog earth, pipette, storage blocks, silk wisp string, engines, factory machine crafting), map_bees.md "Bee recipes" (shaped and shapeless), map_trees.md "Tree and farm recipes" NEW (planks, slabs, fences, stairs, fireproof planks, grafter, analyzer, arboreal chest), map_goods.md "Goods recipes" NEW (bags, letters, stamps, catalogue, mailbox, trade station, infuser). Folder: mods/forestry/content/data/forestry/horizon/recipe/. Farm recipes stay in the farm parts.

### core_items: recipes smelting

Furnace: apatite ore, tin ore, peat to ash (xp 0) (map_core.md); all logs to charcoal, xp 0.15 (map_trees.md). Copper ore and vanilla storage blocks noted only. Folder: horizon/recipe/.

### core_items: recipes squeezer

Folder mods/forestry/content/data/forestry/squeezer/. Core: apple and carrot to juice and mulch (mode settings), wheat seeds and potatoes to seed oil, phosphor x2 with cobblestone to 1600 mB lava, cactus to 500 mB water, snowball with ice shard x4 to 4000 mB ice. Trees: cherry, walnut, chestnut, lemon, plum, papaya, dates (time 10 to 70). Bees: honey from honeydew and honey drop, lava from phosphor with sand, red sand, dirt. Multipliers are mode settings: keep the keys.

### core_items: recipes carpenter

Folder mods/forestry/content/data/forestry/carpenter/. Core rows (map_core.md carpenter list: casings, wood pulp, paper, humus, bog earth, hardened casing, circuit boards, soldering iron, iodine and dissipation charges, carton, woven silk, kits, pulsating mesh), bees rows (beealyzer, scented paneling, candles, flutterlyzer), trees treealyzer row, goods rows (stamps, letters, crate packing and unpacking, wood crate, T2 backpacks).

### core_items: recipes fabricator

Folder mods/forestry/content/data/forestry/fabricator/ (fluid mB molten glass): 13 electron tubes (500 mB), stained glass 16 colours (4000 mB), clear glass from propolis (4000 mB), fireproof logs and planks (map_trees.md, 58 rows). Melting table in fabricator_smelting/: glass block 1000 mB at 1000, glass pane 375 at 1000, sand and red sand 1000 at 3000, sandstone 4000 at 4800.

### core_items: recipes moistener

Folder mods/forestry/content/data/forestry/moistener/: wheat to mouldy wheat (300 time), mouldy to decaying (600), decaying to mulch (900) from the factory preInit; seeds to mycelium (5000), cobblestone to mossy cobblestone (20000), stone brick to mossy stone brick (20000).

### core_items: recipes fermenter

Folder mods/forestry/content/data/forestry/fermenter/: saplings (6 metas), cactus, wheat, potato (2 x wheat yield), sugar cane, mushrooms to biomass (yield settings); bees honeydew row; map_trees sapling row. Fuels from preInit: compost value 48 cycles 250, fertilizer compound value 56 cycles 200 (mode settings).

### core_items: recipes still

Folder mods/forestry/content/data/forestry/still/: 10 mB biomass to 3 mB ethanol, 100 cycles (map_core.md); 10 mB short mead to 5 mB mead, 100 (map_bees.md). Legacy honey row only if the legacy fluid exists.

### core_items: recipes centrifuge

Folder mods/forestry/content/data/forestry/centrifuge/: the 15 comb rows of map_bees.md "Bee recipes" (time 20, propolis silky row time 5). Irradiated comb has no products.

### core_items: recipes solder

Folder mods/forestry/content/data/forestry/solder/: electron tube emerald to machine.upgrade speed 1, blaze to speed 2, gold to efficiency 1 (map_core.md). Farm solder rows stay in the farm parts.

## Open questions

- Carpenter pulsating mesh row outputs an ender pearl (map_core.md). Check the Java before the recipe ticket is built.
- Research note and catalyst vial: not read.
- Centrifuge: no row in map_core.md or the trees and goods maps; the comb table is map_bees.md only.
