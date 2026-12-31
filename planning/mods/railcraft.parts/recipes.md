# RustyRails recipes

Every recipe registered by the Java in `assets/decompiled/rustyrails/rustyrails/common` (Minecraft 1.4.7). Item and block codes follow `letters.md` (`amq.*` blocks, `up.*` items). Dye and ore-dictionary names are in quotes (`"ingotSteel"`). `_` in a shape row is an empty slot. A row count `xN` is the output stack size (`getItem(n)`, `new ur(x, n)` or `stack.a = n`). No count given means 1.

Kinds and where each API lives:

| Kind | Java call | Where it is |
|---|---|---|
| Crafting table, shaped | `CraftingPlugin.addShapedRecipe`, `addShapedOreRecipe`, `wn.a().b().add(ShapedOreRecipe)` | this file, section 1 |
| Crafting table, shapeless | `CraftingPlugin.addShapelessRecipe`, `wn.a().b(out, Object[])` | section 2 |
| Rolling machine (3x3 shaped) | `RustyRailsCraftingManager.rollingMachine.addRecipe`, `RollingMachineCraftingManager.getRecipeList().add` | section 3 |
| Furnace smelting | `wj.a().addSmelting` | section 4 |
| Coke oven | `cokeOven.addRecipe` | section 5 |
| Blast furnace | `blastFurnace.addRecipe` | section 6 |
| Rock crusher | `rockCrusher.addRecipe` | section 7 |
| Track recipes | `EnumTrack#registerRecipe` | section 8 |
| External (needs another mod) | IC2, BuildRust, Forustry | section 9 |

Config conditions: "sub-block X" means `RustyRailsConfig.isSubBlockEnabled("rc.<tag>")` and the module is loaded. Most machine recipes sit behind that check. "cart X" means `isCartEnabled`. "recipe X" means `getRecipeConfig("<key>")`, default in the config list of `registry.md` section 5.

---

## 1. Crafting table, shaped

### 1.1 Machines and multi-blocks (`ModuleFactory`, `ModuleEnergy`, `ModuleTransport`, `ModuleAutomation`, `ModuleChunkLoading`, `ModuleLocomotives`)

| Result | Shape (rows) | Ingredients | Condition | Source |
|---|---|---|---|---|
| Coke Oven (`alpha COKE_OVEN`) x1 | `MBM / BMB / MBM` | M sand (`amq.H`), B brick (`up.aH`) | sub-block coke oven | ModuleFactory:43 |
| Steam Oven (`alpha STEAM_OVEN`) x4 | `SSS / SFS / SSS` | S steel plate (`RustyRailsPartItems.getPlateSteel`), F furnace (`amq.aE`) | sub-block steam oven | ModuleFactory:57 |
| Blast Furnace Brick (`alpha BLAST_FURNACE`) x4 | `MBM / BPB / MBM` | M soul sand (`amq.bf`), B nether brick (`amq.bD`), P magma cream (`up.bx`) | sub-block blast furnace | ModuleFactory:64 |
| Rock Crusher (`alpha ROCK_CRUSHER`) x4 | `PDP / DSD / PDP` | D diamond (`up.n`), P piston (`amq.ac`), S `"blockSteel"` | sub-block rock crusher | ModuleFactory:102 (ore dict) |
| Infernal Brick cube x2 (`EnumCube.INFERNAL_BRICK`) | `MB / BM` | B nether brick (`amq.bD`), M soul sand (`amq.bf`) | cube infernal, STRUCTURES | ModuleStructures:123 |
| Sandy Brick cube x1 (`EnumCube.SANDY_BRICK`) | `BM / MB` | B brick (`up.aH`), M sand (`amq.H`) | cube sandy, STRUCTURES | ModuleStructures:112 |
| Concrete Block cube x8 | `SIS / ISI / SIS` | I rebar (`RustyRailsPartItems.getRebar`), S stone (`amq.w`) | cube concrete, FACTORY and rolling machine enabled | ModuleStructures:93-97 |
| Concrete Block cube x4 (else branch) | `_S_ / SIS / _S_` | I iron ingot (`up.o`), S stone (`amq.w`) | cube concrete, else branch | ModuleStructures:98-101 |
| Steel Block (`EnumCube.STEEL_BLOCK`) x1 | `III / III / III` | I `"ingotSteel"` (ore dict, crafting table) | cube steel | ModuleFactory:252 |
| World Anchor (`alpha WORLD_ANCHOR`) x1 | `gog / dpd / gog` | d diamond (`up.n`), g gold ingot (`up.p`), p ender pearl (`up.bn`), o obsidian (`amq.as`) | sub-block world anchor | ModuleChunkLoading:34 |
| Personal Anchor (`alpha PERSONAL_ANCHOR`) x1 | `gog / dpd / gog` | d emerald (`up.bH`), g gold ingot, p ender pearl, o obsidian | sub-block personal anchor | ModuleChunkLoading:48 |
| Anchor Sentinel (`beta SENTINEL`) x1 | `_p_ / _o_ / ogo` | g gold ingot, p ender pearl, o obsidian | sub-block sentinel | ModuleChunkLoading:62 |
| Feed Station (`alpha FEED_STATION`) x1 | `PCP / CSC / PCP` | P `"plankWood"`, C golden carrot (`up.bP`), S steel plate if FACTORY loaded, else iron block (`amq.al`) | sub-block feed station | ModuleAutomation:90 |
| Iron Tank Wall (`beta TANK_IRON_WALL`) x4 | `PP / PP` | P iron plate (`RustyRailsPartItems.getPlateIron`) | sub-block tank wall | ModuleTransport:46 |
| Iron Tank Gauge (`beta TANK_IRON_GAUGE`) x4 | `GPG / PGP / GPG` | P iron plate, G glass pane (`amq.bt`) | sub-block tank gauge | ModuleTransport:58 |
| Iron Tank Valve (`beta TANK_IRON_VALVE`) x4 | `GPG / PLP / GPG` | P iron plate, L lever (`amq.aM`), G iron bars (`amq.bs`) | sub-block tank valve | ModuleTransport:70 |
| Water Tank Siding (`alpha TANK_WATER`) x6 | `WWW / ISI / WWW` | W `"plankWood"`, I iron ingot (`up.o`), S slime ball (`up.aM`) | sub-block water tank | ModuleTransport:35 |
| Hobbyist's Steam Engine (`beta ENGINE_STEAM_HOBBY`) x1 | `NNN / _C_ / GPG` | N gold nugget (`up.bq`), C glass (`amq.P`), P piston (`amq.ac`), G gold-plate gear (`ItemGear` GOLD_PLATE) | sub-block hobby engine | ModuleEnergy:31 |
| Commercial Steam Engine (`beta ENGINE_STEAM_LOW`) x1 | `III / _C_ / GPG` | I iron plate, C glass, P piston, G iron gear (`ItemGear` IRON) | sub-block low engine | ModuleEnergy:44 |
| Industrial Steam Engine (`beta ENGINE_STEAM_HIGH`) x1 | `III / _C_ / GPG` | I steel plate, C glass, P piston, G steel gear (`ItemGear` STEEL) | sub-block high engine | ModuleEnergy:69 |
| Solid Fueled Firebox (`beta BOILER_FIREBOX_SOLID`) x1 | `BBB / BCB / BFB` | B brick (`up.aH`), C fire charge (`up.bE`), F furnace (`amq.aE`) | sub-block firebox solid | ModuleEnergy:93 |
| Liquid Fueled Firebox (`beta BOILER_FIREBOX_LIQUID`) x1 | `PBP / GCG / PFP` | P steel plate, B bucket (`up.aw`), G iron bars (`amq.bs`), C fire charge (`up.bE`), F furnace (`amq.aE`) | sub-block firebox liquid | ModuleEnergy:104 |
| Low Pressure Boiler (`beta BOILER_TANK_LOW_PRESSURE`) x1 | `P / P` | P iron plate | sub-block boiler low | ModuleEnergy:130 |
| High Pressure Boiler (`beta BOILER_TANK_HIGH_PRESSURE`) x1 | `P / P` | P steel plate | sub-block boiler high | ModuleEnergy:142 |
| Steam Turbine Housing (`alpha TURBINE`) x3 | `BPB / P_P / BPB` | P steel plate, B `"blockSteel"` (ore dict) | sub-block turbine | ModuleEnergy:153 |
| Item Loader (`gamma ITEM_LOADER`) x1 | `L / D` | L dispenser (`amq.S`), D detector ITEM (or pressure plate `amq.aN` if no detector) | sub-block item loader | ModuleTransport:85-87 |
| Advanced Item Loader (`gamma ITEM_LOADER_ADVANCED`) x1 | `IRI / RLR / ISI` | I `"ingotSteel"`, R redstone (`up.aC`), S steel shovel (`RustyRailsToolItems.getSteelShovel`), L the item loader | sub-block advanced item loader | ModuleTransport:94 |
| Item Unloader (`gamma ITEM_UNLOADER`) x1 | `D / L` | D detector ITEM (or `amq.aN`), L dispenser (`amq.S`) | sub-block item unloader | ModuleTransport:110-112 |
| Advanced Item Unloader (`gamma ITEM_UNLOADER_ADVANCED`) x1 | `IRI / RLR / ISI` | I `"ingotSteel"`, R redstone, S steel shovel, L the item unloader | sub-block advanced unloader | ModuleTransport:119 |
| Liquid Loader (`gamma LIQUID_LOADER`) x1 | `GLG / G_G / GDG` | G glass (`amq.P`), L dispenser (`amq.S`), D detector TANK (or `amq.aN`) | sub-block liquid loader | ModuleTransport:141 |
| Liquid Unloader (`gamma LIQUID_UNLOADER`) x1 | `GDG / G_G / GLG` | G glass, L dispenser, D detector TANK (or `amq.aN`) | sub-block liquid unloader | ModuleTransport:160 |
| Cart Dispenser (`gamma DISPENSER_CART`) x1 | `ML` | M minecart (`up.az`), L dispenser (`amq.S`) | sub-block cart dispenser | ModuleAutomation:79 |
| Train Dispenser (`gamma DISPENSER_TRAIN`) x1 | `rcr / cdc / rcr` | c crowbar (`RustyRailsToolItems.getCrowbar`, any damage), d Cart Dispenser item, r redstone (`up.aC`) | module TRAIN | ModuleTrain:35 |
| Steam Locomotive (cart `LOCO_STEAM`) x1 | `TTF / TTF / BMM` | T tank (high-pressure boiler tank, else low, else iron tank wall, else steel ingot, else iron ingot), F firebox (solid, else blast furnace, else furnace `amq.aE`), B iron bars (`amq.bs`), M minecart | locomotives | ModuleLocomotives:68 |
| Track Relayer Cart (`TRACK_RELAYER`) x1 | `YLY / RSR / DMD` | Y `"dyeYellow"`, L redstone lamp (`amq.bO`), R blaze rod (`up.bo`), D diamond pickaxe (`up.B`), S `"blockSteel"`, M minecart | cart track relayer | ModuleAutomation:157 |
| Undercutter Cart (`UNDERCUTTER`) x1 | `YLY / RSR / DMD` | Y `"dyeYellow"`, L redstone lamp, R piston (`amq.ac`), D diamond shovel (`up.A`), S `"blockSteel"`, M minecart | cart undercutter | ModuleAutomation:176 |
| Tunnel Bore Cart (`ItemTunnelBore`) x1 | `ICI / FCF / _S_` | I `"blockSteel"`, C minecart, F furnace (`amq.aE`), S chest minecart (`up.aN`) | cart bore | ModuleAutomation:116 |
| Steel Bore Head (`ItemBoreHeadSteel`) x1 | `III / IDI / III` | I `"ingotSteel"`, D `"blockSteel"` | tool bore head steel | ModuleAutomation:132 |
| Iron Bore Head (`ItemBoreHeadIron`) x1 | `III / IDI / III` | I `"ingotSteel"`, D iron block (`amq.al`) | tool bore head iron | ModuleAutomation:141 |
| Diamond Bore Head (`ItemBoreHeadDiamond`) x1 | `III / IDI / III` | I `"ingotSteel"`, D diamond block (`amq.aA`) | tool bore head diamond | ModuleAutomation:123 |
| Anchor Cart (`ANCHOR`) x1 | `A / M` | A world anchor item, M minecart (`up.az`) | cart anchor | ModuleChunkLoading:81 |
| Personal Anchor Cart (`ANCHOR_PERSONAL`) x1 | `A / M` | A personal anchor item, M minecart | cart anchor personal | ModuleChunkLoading:104 |
| Tank Cart (`TANK`) x1 | `T / M` | T Iron Tank Gauge (`beta TANK_IRON_GAUGE`), M minecart | cart tank, gauge sub-block | ModuleTransport:178 |
| Tank Cart (`TANK`) x1, alt | `GGG / GMG / GGG` | G glass (`amq.P`), M minecart | cart tank | ModuleTransport:180 |
| TNT Cart (`TNT`) x1 | `WTW / WWW` | T TNT (`amq.ap`), W `"slabWood"` | cart TNT | ModuleExtras:34 |
| Work Cart (`WORK`) x1 | `B / M` | B crafting table (`amq.aB`), M minecart | cart work | ModuleExtras:52 |
| Halloween Pumpkin Cart (`PUMPKIN`) x1 | `GGG / WPW / WWW` | G gunpowder (`up.M`), P pumpkin block (`amq.bd`), W `"slabWood"` | seasonal, month index 9 or 10 (Oct, Nov) | ModuleSeasonal:36 |
| Christmas Gift Cart (`GIFT`) x1 | `GGG / WEW / WWW` | G gunpowder (`up.M`), E emerald (`up.bH`), W `"slabWood"` | seasonal, month index 11 or 0 (Dec, Jan) | ModuleSeasonal:59 |

Note: the Feed Station, Anchor Sentinel and personal anchor gate on their own sub-block flag. Detector recipes are in 1.2.

### 1.2 Detectors (`ModuleAutomation`, `ModuleTrain`, `ModuleTransport`)

All detectors are `"XXX / XPX / XXX"`, 8 X plus P. P is stone pressure plate (`amq.aN`). Output count 1, meta = `BlockDetector.Detector` ordinal, which the table names.

| Detector | X | Condition | Source |
|---|---|---|---|
| ITEM | `"plankWood"` (ore dict) | AUTOMATION | ModuleAutomation:43 |
| ANY | stone (`amq.w`) | AUTOMATION | ModuleAutomation:44 |
| EMPTY | stone brick meta 0 (`amq.bp`,0) | AUTOMATION | ModuleAutomation:45 |
| MOB | stone brick meta 1 (mossy, `amq.bp`,1) | AUTOMATION | ModuleAutomation:48 |
| MOB (second recipe) | mossy cobblestone (`amq.ar`) | AUTOMATION | ModuleAutomation:51 |
| POWERED | cobblestone (`amq.z`) | AUTOMATION | ModuleAutomation:52 |
| PLAYER | stone slab meta 0 (`amq.an`,0) | AUTOMATION | ModuleAutomation:53 |
| EXPLOSIVE | `"slabWood"` (ore dict) | AUTOMATION | ModuleAutomation:56 |
| ANIMAL | oak log meta 0 (`amq.M`,0) | AUTOMATION | ModuleAutomation:59 |
| AGE | log meta 1 (`amq.M`,1) | AUTOMATION | ModuleAutomation:62 |
| ADVANCED | `"ingotSteel"` (ore dict) | AUTOMATION | ModuleAutomation:65 |
| TANK | brick (`up.aH`) | AUTOMATION | ModuleAutomation:68 |
| SHEEP | wool meta 0 (`amq.ae`,0) | AUTOMATION | ModuleAutomation:69 |
| VILLAGER | leather (`up.aF`) | AUTOMATION | ModuleAutomation:70 |
| LOCOMOTIVE | Infernal Brick cube (`EnumCube.INFERNAL_BRICK`) | cube infernal | ModuleAutomation:190 |
| TRAIN | nether brick (`amq.bD`) | module TRAIN, `ModuleTrain:24` (`RustyRailsBlocks.getBlockDetector`) | ModuleTrain:24 |
| ENERGY | `"ingotTin"` (ore dict) plus pressure plate | IC2 module (section 9) | ModuleIC2:114 |

Detector metas are the `BlockDetector.Detector` ordinals (enum order not read: UNSURE).

### 1.3 Signals (`ModuleSignals`, `blocks/signals`)

Each signal output is `structure.getItem()` (count 1). Shapes use `"dyeWhite"`, `"dyeRed"`, `"dyeBlack"` (ore dict). Receiver/controller/signal circuit = section 1.6. Signal lamp = section 1.5.

| Result (`EnumSignal`) | Shape | Ingredients | Source |
|---|---|---|---|
| Block Signal (`BLOCK_SIGNAL`) | `LCI / _BI / ___` | L signal lamp, C signal circuit, I iron ingot (`up.o`), B `"dyeBlack"` | ModuleSignals:24 |
| Dual-Head Block Signal (`DUAL_HEAD_BLOCK_SIGNAL`) | `LCI / _BI / LRI` | L signal lamp, C signal circuit, R receiver circuit, I iron ingot, B `"dyeBlack"` | ModuleSignals:33 |
| Distant Signal (`DISTANT_SIGNAL`) | `LCI / _BI / ___` | L signal lamp, C receiver circuit, I iron ingot, B `"dyeBlack"` | ModuleSignals:55 |
| Dual-Head Distant Signal (`DUAL_HEAD_DISTANT_SIGNAL`) | `LRI / _BI / LRI` | L signal lamp, R receiver circuit, I iron ingot, B `"dyeBlack"` | ModuleSignals:64 |
| Switch Lever (`SWITCH_LEVER`) | `RBW / PLI` | R `"dyeRed"`, B `"dyeBlack"`, W `"dyeWhite"`, P piston, L lever (`amq.aM`), I iron ingot | ModuleSignals:73 |
| Switch Lever (`SWITCH_LEVER`), alt | `RBW / ILP` | same ingredients, L lever in the middle column | ModuleSignals:74 |
| Switch Motor (`SWITCH_MOTOR`) | `RBW / PCI` | R red, B black, W white, P piston, C receiver circuit, I iron ingot | ModuleSignals:81 |
| Switch Motor (`SWITCH_MOTOR`), alt | `RBW / ICP` | same ingredients | ModuleSignals:84 |
| Signal Receiver Box (`BOX_RECEIVER`) | `ICI / IRI` | I iron ingot, R redstone (`up.aC`), C receiver circuit | ModuleSignals:93 |
| Signal Controller Box (`BOX_CONTROLLER`) | `ICI / IRI` | I iron ingot, R redstone, C controller circuit | ModuleSignals:100 |
| Signal Capacitor Box (`BOX_CAPACITOR`) | `ICI / IRI` | I iron ingot, R redstone, C repeater (`up.bb`) | ModuleSignals:107 |
| Signal Block Relay Box (`BOX_BLOCK_RELAY`) | `ICI / IRI` | I iron ingot, R redstone, C signal circuit | ModuleSignals:114 |

The shapes above are 2 or 3 rows as the Java gives them; a blank row is a row of spaces.

### 1.4 Posts and walls (`ModuleStructures`, `EnumWall`)

| Result | Shape | Ingredients | Source |
|---|---|---|---|
| Stone Post (`EnumPost.STONE`) x8 | `SIS / SIS / SIS` | I rebar (`RustyRailsPartItems.getRebar`), S stone (`amq.w`) | ModuleStructures:38 |
| Wood Post (`EnumPost.WOOD`) x4 | shapeless: 1 wood tie | wood tie (`RustyRailsPartItems.getTieWood`) | ModuleStructures:34 |
| Metal Post (`EnumPost.METAL`) x8 per colour | `III / IDI / III` | I metal post (raw, `EnumPost.METAL.getItem()`), D dye of that colour | ModuleStructures:69 |
| Metal Post (each colour), alt | `III / IDI / III` | I any-colour metal post (`BlockPostMetal.getItem(1,-1)`), D dye | ModuleStructures:70 |

Note: `ModuleStructures:99` and `:102` are the concrete cube branches (section 1.1), not posts. The stone post has one recipe (line 38).

Metal posts: section 3 (rolling machine) and the 16 colours loop in section 1.4 (each colour has 2 recipes: raw and any-colour), so 32 colour recipes total. Note `EnumColor` has 16 values.

Walls: section 1.5.

### 1.5 Walls, cubes and misc blocks (`EnumWall`, `ModuleFactory`)

| Result | Shape | Ingredients | Condition | Source |
|---|---|---|---|---|
| Infernal Brick Wall, Sandy Brick Wall, Concrete Wall, Snow Wall, Ice Wall, Stone Brick Wall, Mossy Stone Brick Wall, Cracked Stone Brick Wall, Chiseled Stone Brick Wall, Brick Wall, Sandstone Wall, Chiseled Sandstone Wall, Smooth Sandstone Wall, Obsidian Wall (14 recipes) x6 each | `SSS / SSS` | S = source: infernal brick cube, sandy brick cube, concrete cube, snow block (`amq.aX`), ice (`amq.aW`), stone brick meta 0-2 and 3 (`amq.bp`), brick block (`amq.ao`), sandstone meta 0-2 (`amq.T`), obsidian (`amq.as`) | STRUCTURES, sub-block wall | EnumWall.registerRecipes |
| Nether Brick Wall x5 | `S_S / SSS` | S nether brick block (`amq.bD`) | STRUCTURES, sub-block wall | EnumWall.registerRecipes |

Walls: 15 recipes. Each wall recipe is added only if its sub-block is enabled. Cube recipes are in 1.1.

Infernal Brick Wall source: `EnumCube.INFERNAL_BRICK`. Concrete: `EnumCube.CONCRETE_BLOCK`. Sandy: `EnumCube.SANDY_BRICK`.

### 1.6 Circuits (`items/ItemCircuit.java`)

Shape `" #S" / "BGR" / "SRL"` for all three. L = dye meta 4 (`up.aW`,4; colour UNSURE), # = repeater (`up.bb`), B = slime ball (`up.aM`), G = gold ingot (`up.p`), S = wool, R = redstone (`up.aC`).

| Result | S (wool) | Source |
|---|---|---|
| Controller Circuit x1 | wool meta 14 (`amq.ae`,14) | ItemCircuit:29 |
| Receiver Circuit x1 | wool meta 13 | ItemCircuit:47 |
| Signal Circuit x1 | wool meta 4 | ItemCircuit:65 |

Note: `up.aW` meta 4 and `amq.ae` wool colour meanings are read from metadata only. Dye colour names in lang are not checked.

### 1.7 Lamps, goggles and tools (`ItemSignalTuner`, `ItemSignalBlockSurveyor`, `ItemGoggles`, `ItemMagnifyingGlass`, `ItemWhistleTuner`, `RustyRailsPartItems`, `RustyRailsToolItems`)

| Result | Shape | Ingredients | Condition | Source |
|---|---|---|---|---|
| Signal Lamp x1 | `PG_ / PYT / PRS` | G `EnumColor.LIME` dye, Y `EnumColor.YELLOW` dye, R `EnumColor.RED` dye, S redstone (`up.aC`), T glowstone dust (`up.aT`), P glass pane (`amq.bt`) | always (`getSignalLamp`) | RustyRailsPartItems:454 |
| Turbine Blade x1 | `I / I / I` | I `"ingotSteel"` | always | RustyRailsPartItems:368 |
| Turbine Disk x1 | `BBB / BAB / BBB` | A `"blockSteel"`, B turbine blade | always | RustyRailsPartItems:396 |
| Turbine Rotor x1 | `DDD` | D turbine disk | always | RustyRailsPartItems:427 |
| Rebar (via rolling machine) | section 3 | | | |
| Stone Tie x1 | `_O_ / ###` | O rebar, # stone slab meta 0 (`amq.an`,0) | always | RustyRailsPartItems:201 |
| Wooden Tie x1 | `_O_ / ###` (x6 variants) | O creosote oil container (`LiquidItems` bucket, bottle, can, wax, refactory, cell), # `"slabWood"` | always | RustyRailsPartItems:193-198 |
| Crowbar x1 | `_RI / RIR / IR_` | I iron ingot (`up.o`), R `"dyeRed"` | crowbar item | RustyRailsToolItems:50 |
| Engineer's Overalls x1 | `III / I_I / I_I` | I blue wool (`amq.ae`,3) | overalls item | RustyRailsToolItems:72 |
| Steel Sword x1 | `_I_ / _I_ / _S_` | I `"ingotSteel"`, S stick (`up.D`) | steel sword | RustyRailsToolItems:91 (crafting table, ore dict) |
| Steel Shovel x1 | `_I_ / _S_ / _S_` | I `"ingotSteel"`, S stick | steel shovel | RustyRailsToolItems:112 (crafting table) |
| Steel Pickaxe x1 | `III / _S_ / _S_` | I `"ingotSteel"`, S stick | steel pickaxe | RustyRailsToolItems:134 (crafting table) |
| Steel Axe x1 | `II_ / IS_ / _S_` | I `"ingotSteel"`, S stick | steel axe | RustyRailsToolItems:156 (crafting table, mirrored) |
| Steel Hoe x1 | `II_ / _S_ / _S_` | I `"ingotSteel"`, S stick | steel hoe | RustyRailsToolItems:177 (crafting table, mirrored) |
| Steel Helmet x1 | `III / I_I` | I `"ingotSteel"` | steel armour | RustyRailsToolItems:199 |
| Steel Chestplate x1 | `I_I / III / III` | I `"ingotSteel"` | steel armour | RustyRailsToolItems:221 |
| Steel Leggings x1 | `III / I_I / I_I` | I `"ingotSteel"` | steel armour | RustyRailsToolItems:243 |
| Steel Boots x1 | `I_I / I_I` | I `"ingotSteel"` | steel armour | RustyRailsToolItems:265 |
| Trackman's Goggles x1 | `GCG / I_I / LLL` | G glass (`amq.bt`), C receiver circuit, I `"ingotSteel"`, L leather (`up.aF`) | goggles | ItemGoggles:25 |
| Magnifying Glass x1 | `_G / S_` | G glass (`amq.bt`), S stick (`up.D`) | always | ItemMagnifyingGlass:26 |
| Whistle Tuner x1 | `N_N / NNN / _N_` | N `"nuggetSteel"` | always | ItemWhistleTuner:19 |

Signal Tuner and Signal Block Surveyor recipes (in `blocks/signals`):

| Result | Shape | Ingredients | Source |
|---|---|---|---|
| Signal Tuner x1 | `_T_ / BRB / ___` (blank third row) | T redstone torch (`amq.aT`), B stone button (`amq.aU`), R receiver circuit | ItemSignalTuner:27 |
| Signal Block Surveyor x1 | `_C_ / BGB / _R_` | C compass (`up.aQ`), G glass pane (`amq.bt`), B stone button (`amq.aU`), R redstone (`up.aC`) | ItemSignalBlockSurveyor:24 |


### 1.8 Nuggets, plates, gears, rails (see sections 2 and 3 for shapeless and rolling)

| Result | Shape | Ingredients | Source |
|---|---|---|---|
| Iron Ingot x1 | `NNN / NNN / NNN` | N `"nuggetIron"` (ore dict) | ItemNugget:36 |
| Steel Ingot x1 | `NNN / NNN / NNN` | N `"nuggetSteel"` | ItemNugget:37 |
| Iron Gear (BuildRust output) | section 9 | | ItemGear:73 |
| Steel Gear x1 | `_I_ / ISI / _I_` | I `"ingotSteel"`, S stone gear (BuildRust) | ItemGear:77 (section 9) |
| Gold-Plate Gear x1 | `_G_ / GSG / _G_` | G gold nugget (`up.bq`), S stone gear (BuildRust) | ItemGear:76 (section 9) |

### 1.9 Track blocks (`EnumTrack`)

Section 8.

### 1.10 Elevator, rails, vanilla track blocks (`RustyRailsBlocks:71`, `ModuleCore:146-156`)

| Result | Shape | Ingredients | Condition | Source |
|---|---|---|---|---|
| Elevator Track x8 (`BlockTrackElevator`) | `IRI / ISI / IRI` | I advanced rail (`getRailAdvanced`), S standard rail (`getRailStandard`), R redstone (`up.aC`) | sub-block elevator | RustyRailsBlocks:71 |
| Vanilla-track Rail x32 (`amq.aJ`) | `I_I / I#I / I_I` | I standard rail, # wooden railbed | `!useOldRecipes()` | ModuleCore:150 |
| Powered Rail x16 (`amq.W`) | `I_I / I#I / IrI` | I advanced rail, # wooden railbed, r redstone | `!useOldRecipes()` | ModuleCore:153 |
| Detector Rail x16 (`amq.X`) | `IsI / I#I / IrI` | I standard rail, # stone pressure plate (`amq.aN`), r redstone, s wooden railbed | `!useOldRecipes()` | ModuleCore:156 |

Note: `RustyRailsBlocks:71` shape `IRI/ISI/IRI` gives `R = up.aC` redstone.


---

## 2. Crafting table, shapeless

| Result | Ingredients | Condition | Source |
|---|---|---|---|
| Iron Nugget x9 | 1 iron ingot (`up.o`) | always | ItemNugget:34 |
| Steel Nugget x9 | 1 steel ingot | always | ItemNugget:35 |
| Standard Rail x1 | 8 vanilla rails (`amq.aJ`) | `!useOldRecipes()` | ModuleCore:169 |
| Minecart (`up.az`) x1 | Chest Minecart (`up.aN`) | always | ModuleCore:178 |
| Minecart (`up.az`) x1 | Furnace Minecart (`up.aO`) | always | ModuleCore:179 |
| Minecart (`up.az`) x1 | Anchor Cart | always | ModuleChunkLoading:82 |
| Minecart (`up.az`) x1 | Personal Anchor Cart | always | ModuleChunkLoading:105 |
| Minecart (`up.az`) x1 | Work Cart | always | ModuleExtras:53 |
| Minecart (`up.az`) x1 | Tank Cart | always | ModuleTransport:183 |
| Filtered Tank Cart x1 | Tank Cart (1) + filled liquid container (`container.filled`) | per liquid container | ModuleTransport:196 |
| Tank Cart x1 | Filtered Tank Cart (1) | | ModuleTransport:197 |
| Wood Post x4 | 1 wood tie | always | ModuleStructures:34 |
| Gunpowder x2 (`up.M`) | `dustSaltpeter` x2, `dustSulfur`, `dustCharcoal` | recipe gunpowder | ModuleWorld:28 (ShapelessOre) |
| Fertilizer (Forustry item) | `dustSaltpeter`, sand x2, dirt x2 | forustry fertilizer | ModuleWorld:37 (section 9) |

Shapeless steel and iron block recipes (also in the shapeless list):

| Result | Ingredients | Condition | Source |
|---|---|---|---|
| Steel Ingot x9 | 1 Block of Steel (`EnumCube.STEEL_BLOCK`) | FACTORY | ModuleFactory:254 |
| Coke Oven Brick (no) | | | |

Note: Chest/furnace minecart conversions (`ModuleCore:178-179`) mean that a vanilla chest or furnace minecart crafts back to a minecart.

---

## 3. Rolling machine (`RustyRailsCraftingManager.rollingMachine`, `RollingMachineCraftingManager`)

Rolling machine is `alpha ROLLING_MACHINE`. These are the recipes it accepts. Ore dict variants go through `getRecipeList().add`.

| Result | Shape | Ingredients | Condition | Source |
|---|---|---|---|---|
| Iron Plate x4 (`ItemPlate` meta 0) | `II / II` | I iron ingot | rolling machine | ItemPlate:41 |
| Steel Plate x4 (meta 1) | `II / II` | I `"ingotSteel"` | rolling machine (ore dict) | ItemPlate:42 |
| Tin Plate x4 (meta 2) | `IT / TI` | I iron ingot, T `"ingotTin"` | rolling machine (ore dict) | ItemPlate:44 |
| Standard Rail x8 (`ItemRail` meta 0) | `I_I / I_I / I_I` | I iron ingot (`up.o`) | rolling machine | ItemRail:24 |
| Standard Rail x6 | same | I `"ingotBronze"` | rolling machine (ore dict) | ItemRail:25 |
| Standard Rail x10 | same | I `"ingotRefinedIron"` | `!ic2.refinedIron.useSteel` | ItemRail:28 |
| Standard Rail x16 | same | I `"ingotSteel"` | rolling machine (ore dict) | ItemRail:32 |
| Advanced Rail x8 (meta 1) | `IRG / IRG / IRG` | I standard rail (`ItemRail` meta 0), R redstone (`up.aC`), G gold ingot (`up.p`) | rolling machine | ItemRail:35 |
| Wooden Rail x8 (meta 2) | `W_I / W_I / W_I` | I standard rail, W wooden tie | rolling machine | ItemRail:37 |
| H.S. Rail x6 (meta 3) | `IBG / IBG / IBG` | I `"ingotSteel"`, B blaze powder (`up.bw`), G gold ingot | rolling machine (ore dict) | ItemRail:38 |
| Reinforced Rail x6 (meta 4) | `IDI / IDI / IDI` | I `"ingotSteel"`, D `"dustObsidian"` | rolling machine (ore dict) | ItemRail:40 |
| Rebar x4 | rows `" I"`, `" I "`, `"I "` | I iron ingot | rolling machine | RustyRailsPartItems:118 |
| Rebar x4 | same | I `"ingotBronze"` | rolling machine (ore dict) | RustyRailsPartItems:119 |
| Rebar x6 | same | I `"ingotRefinedIron"` | rolling machine (ore dict) | RustyRailsPartItems:121 |
| Rebar x8 | same | I `"ingotSteel"` | rolling machine (ore dict) | RustyRailsPartItems:123 |
| Metal Post x16 (`EnumPost.METAL`) | `III / _I_ / III` | I iron ingot | rolling machine, FACTORY | ModuleStructures:43 |
| Metal Post x16 | `I_I / III / I_I` | I iron ingot | rolling machine | ModuleStructures:44 |
| Metal Post x32 | `III / _I_ / III` | I `"ingotSteel"` | rolling machine (ore dict) | ModuleStructures:46 |
| Metal Post x32 | `I_I / III / I_I` | I `"ingotSteel"` | rolling machine (ore dict) | ModuleStructures:48 |
| Metal Post x12 | `III / _I_ / III` | I `"ingotBronze"` | rolling machine (ore dict) | ModuleStructures:51 |
| Metal Post x12 | `I_I / III / I_I` | I `"ingotBronze"` | rolling machine (ore dict) | ModuleStructures:53 |
| Metal Post x20 | `III / _I_ / III` | I `"ingotRefinedIron"` | rolling machine (ore dict) | ModuleStructures:56 |
| Metal Post x20 | `I_I / III / I_I` | I `"ingotRefinedIron"` | rolling machine (ore dict) | ModuleStructures:58 |

Rolling machine recipes: 23 (plates 3, rails 8, rebar 4, metal posts 8). Source call sites: 23.

Note: a `_` in a row is a space. Rebar's pattern is 2 columns in the first row.

---

## 4. Furnace smelting (`wj.a().addSmelting`)

| Input | Output | XP | Condition | Source |
|---|---|---|---|---|
| Coal (`up.m`, meta 0) | 2 Creosote Oil Bottle (`LiquidItems.getCreosoteOilBottle(2)`) | 0.0 | recipe creosote furnace or COKE_OVEN not enabled | ModuleCore:192 |
| Charcoal (`up.m`, meta 1) | 1 Creosote Oil Bottle | 0.0 | same | ModuleCore:193 |

---

## 5. Coke oven (`cokeOven.addRecipe`)

Input, output, creosote output, cook ticks.

| Input | Output | Creosote | Cook ticks | Condition | Source |
|---|---|---|---|---|---|
| Coal (`up.m`, meta 0) | Coal Coke (`RustyRailsToolItems.getCoalCoke`) x1 | 500 mB | 3000 | coal coke item not null | ModuleFactory:46 |
| Rubber wood log (IC2) | Charcoal (`up.m`, meta 1) x1 | 250 mB | 3000 | IC2 installed | ModuleFactory:51 (section 9) |
| Every log in the ore dict `logWood` | Charcoal x1 | 250 mB | 3000 | none | ModuleFactory:313 |

Coke oven multi-block 3x3x3 hollow.

---

## 6. Blast furnace (`blastFurnace.addRecipe`)

Burn time `burnTime = 1200`; `recycleTime = burnTime / 2 = 600`. Fuel is charcoal (`up.m` meta 1). The `addRecipe` form is (input id, damage or -1, cook ticks, output) or (input stack, strict, cook ticks, output).

| Input | Output | Cook ticks | Strict damage | Condition | Source |
|---|---|---|---|---|---|
| Iron Ingot (`up.o`) | 1 steel ingot | 1200 | any | always | ModuleFactory:73 |
| Iron Helmet (`up.ad`) | 5 steel ingots | 6000 | any | always | ModuleFactory:74 |
| Iron Chestplate (`up.ae`) | 8 steel ingots | 9600 | any | always | ModuleFactory:75 |
| Iron Leggings (`up.af`) | 7 steel ingots | 8400 | any | always | ModuleFactory:76 |
| Iron Boots (`up.ag`) | 4 steel ingots | 4800 | any | always | ModuleFactory:77 |
| Iron Sword (`up.q`) | 2 steel ingots | 2400 | any | always | ModuleFactory:78 |
| Iron Shovel (`up.f`) | 1 steel ingot | 1200 | any | always | ModuleFactory:79 |
| Iron Pickaxe (`up.g`) | 3 steel ingots | 3600 | any | always | ModuleFactory:80 |
| Iron Hoe (`up.P`) | 2 steel ingots | 2400 | any | always | ModuleFactory:81 |
| Crowbar | 3 steel ingots | 3600 (`burnTime*3`) | strict (match stack) | crowbar | ModuleFactory:84 |
| Crowbar | 3 steel ingots | 3840 | input damage 0 | crowbar | RustyRailsToolItems:51 |
| Steel Helmet | 4 steel ingots | 2400 (600*4) | not strict | steel armour | ModuleFactory:86 |
| Steel Chestplate | 6 steel ingots | 3600 (600*6) | not strict | steel armour | ModuleFactory:87 |
| Steel Leggings | 5 steel ingots | 3000 (600*5) | not strict | steel armour | ModuleFactory:88 |
| Steel Boots | 3 steel ingots | 1800 (600*3) | not strict | steel armour | ModuleFactory:89 |
| Steel Sword | 1 steel ingot | 600 | not strict | steel sword | ModuleFactory:90 |
| Steel Pickaxe | 2 steel ingots | 1200 (600*2) | not strict | steel pickaxe | ModuleFactory:91-92 |
| Steel Hoe | 1 steel ingot | 600 | not strict | steel hoe | ModuleFactory:93 |
| Iron Plate (`ItemPlate` meta 0) | 1 steel ingot | 1280 | damage 0 | always | ItemPlate:46 |
| Iron Tank Wall | 1 steel ingot | 1280 | strict | tank wall | ModuleTransport:47 |
| Iron Tank Gauge | 1 steel ingot | 1280 | strict | tank gauge | ModuleTransport:59 |
| Iron Tank Valve | 1 steel ingot | 1280 | strict | tank valve | ModuleTransport:73 |
| Commercial Steam Engine (`ENGINE_STEAM_LOW`) | 12 steel ingots | 15360 | strict | low engine | ModuleEnergy:58 |
| Low Pressure Boiler | 2 steel ingots | 2560 | strict | boiler low | ModuleEnergy:131 |
| Block of Iron (`amq.al`) | 1 Block of Steel | 11520 | any | BLAST_FURNACE enabled | ModuleFactory:258 |

Blast furnace recipes: 25 in section 6. Steel-tool and steel-armour recipes use `RustyRailsToolItems.getSteel*()` outputs.

Alternate steel-ingot furnace recipe when the blast furnace is off: `registerAltSteelFurnaceRecipe` (ModuleFactory:308, UNSURE: not read).

---

## 7. Rock crusher (`rockCrusher.addRecipe`)

Output chances are the value after each stack. One line per recipe. Chance `1.0` is always, `0.001` is 0.1%.

| Input (block or item, meta) | Outputs (chance) | Source |
|---|---|---|
| Obsidian (`amq.as`,0) | Crushed Obsidian cube 1.0; Obsidian Dust 0.25 | ModuleFactory:107 |
| Crushed Obsidian cube | Obsidian Dust 1.0; Obsidian Dust 0.25 | ModuleFactory:111 |
| Coke Oven (machine) | Brick x3 1.0; Brick x1 0.5; Sand x1 0.25 (five entries) | ModuleFactory:120 |
| Blast Furnace (machine) | Nether Brick (`amq.bD`) 0.75; Soul Sand (`amq.bf`) 0.75; Blaze Powder (`up.bw`) 0.05 | ModuleFactory:125 |
| World Anchor (machine) | Crushed Obsidian 1.0; Crushed Obsidian 0.5; Diamond (`up.n`) 0.5; Obsidian (`amq.as`) 0.25; Obsidian Dust 0.25; Gold Nugget x16 1.0; Gold Nugget x8 0.5; Gold Nugget x8 0.5; Gold Nugget x4 0.5 | ModuleFactory:136 |
| Personal Anchor (machine) | Crushed Obsidian 1.0; Crushed Obsidian 0.5; Emerald (`up.bH`) 0.5; Obsidian 0.25; Obsidian Dust 0.25; Gold Nugget x16 1.0; x8 0.5; x8 0.5; x4 0.5 | ModuleFactory:147 |
| Cobblestone (`amq.z`) | Gravel (`amq.I`) 1.0; Flint (`up.ap`) 0.1 | ModuleFactory:151 |
| Mossy Cobblestone (`amq.ar`) | Gravel 1.0; Vine (`amq.bx`) 0.1 | ModuleFactory:155 |
| Gravel (`amq.I`) | Sand (`amq.H`) 1.0; Gold Nugget (`up.bq`) 0.001; Diamond (`up.n`) 0.00005 | ModuleFactory:160 |
| Stone (`amq.w`) | Cobblestone 1.0 | ModuleFactory:163 |
| Sandstone (`amq.T`, any) | Sand 1.0 | ModuleFactory:166 |
| Brick block (`amq.ao`) | Brick x3 1.0; Brick x1 0.5 | ModuleFactory:170 |
| Clay block (`amq.aZ`) | Clay Ball (`up.aI`) x4 1.0 | ModuleFactory:173 |
| Stone Bricks (`amq.bp`, any) | Cobblestone 1.0 | ModuleFactory:176 |
| Cobblestone Stairs (`amq.aK`) | Gravel 1.0 | ModuleFactory:179 |
| Stone Brick Stairs (`amq.bA`) | Cobblestone 1.0 | ModuleFactory:182 |
| Nether Brick Stairs (`amq.bF`) | Nether Brick 1.0 | ModuleFactory:185 |
| Brick Stairs (`amq.bz`) | Brick x4 1.0; Brick x1 0.5; Brick x1 0.5 | ModuleFactory:190 |
| Stone Slab meta 0 (`amq.an`,0) | Cobblestone 0.45 | ModuleFactory:193 |
| Stone Slab meta 1 (`amq.an`,1) | Sand 0.45 | ModuleFactory:196 |
| Stone Slab meta 3 (`amq.an`,3) | Gravel 0.45 | ModuleFactory:199 |
| Stone Slab meta 4 (`amq.an`,4) | Brick 1.0; Brick 0.75 | ModuleFactory:203 |
| Stone Slab meta 5 (`amq.an`,5) | Cobblestone 0.45 | ModuleFactory:206 |
| Ice (`amq.aW`) | Snow Block (`amq.aX`) 0.85; Snowball (`up.aD`) 0.25 | ModuleFactory:210 |
| Nether Brick Fence (`amq.bE`) | Nether Brick 1.0 | ModuleFactory:213 |
| Glowstone (`amq.bg`) | Glowstone Dust (`up.aT`) x3 1.0; Glowstone Dust 0.75 | ModuleFactory:217 |
| Redstone Lamp (`amq.bO`) | Glowstone Dust x3 1.0; Glowstone Dust 0.75; Redstone (`up.aC`) x3 1.0; Redstone 0.75 | ModuleFactory:223 |
| Snow Block (`up.aX`, item) | Dye meta 15 (bone meal, `up.aW`,15) x4 1.0 | ModuleFactory:226 |
| Blaze Rod (`up.bo`) | Blaze Powder (`up.bw`) x2 1.0; Blaze Powder 0.25; Blaze Powder 0.25; Blaze Powder 0.25 | ModuleFactory:232 |
| Charcoal (`up.m`, meta 1) | Charcoal Dust (`RustyRailsPartItems.getDustCharcoal`) 1.0 | ModuleFactory:235 |
| Ore-dict ores (loop) | not read | ModuleFactory:298 (UNSURE) |

Note: at ModuleFactory:226 the input `up.aX` is the item bone (items map), not `amq.aX` snow block.

---

## 8. Track recipes (`EnumTrack#registerRecipe`)

Output count = `2 * recipeOutput`, where `recipeOutput` is the fifth constructor argument of each track (8 gives 16, 16 gives 32, 4 gives 8, 1 gives 2). Condition: track sub-block enabled. Shorthand: `railStandard` = Standard Rail, `railWood` = Wooden Rail (meta 2), `railAdvanced` = Advanced Rail (meta 1), `railSpeed` = H.S. Rail (meta 3), `railReinforced` = Reinforced Rail (meta 4), `woodRailbed` = Wooden Railbed (meta 0), `stoneRailbed` = Stone Railbed (meta 1), `reinforcedRailbed` = `amq.as` obsidian if old recipes, else stone railbed, `woodTie` = Wooden Tie, `crowbar` = Crowbar with damage wildcard (`b(-1)`).

| Track (`EnumTrack`) | Output x | Shape | Ingredients | Source (EnumTrack line) |
|---|---|---|---|---|
| BOARDING | 16 | `IrI / IbI / IsI` | I advanced, r redstone, b stone pressure plate (`amq.aN`), s wood railbed | 177 |
| BOARDING_TRAIN | 16 | `IrI / IbI / IsI` | I advanced, r repeater (`up.bb`), b `amq.aN`, s wood railbed | 180 |
| ONEWAY | 16 | `IbI / IsI / IpI` | I standard, b `amq.aN`, s wood railbed, p piston (`amq.ac`) | 183 |
| CONTROL | 32 | `IrI / GsG / IrI` | I standard, G advanced, s wood railbed, r redstone | 186 |
| HOLDING | 16 | `IsI / IbI / IrI` | I advanced, s wood railbed, b `amq.aN`, r redstone | 189 |
| HOLDING_TRAIN | 16 | `IsI / IbI / IrI` | I advanced, s wood railbed, b `amq.aN`, r repeater | 192 |
| LOCKDOWN | 16 | `IbI / IrI / IsI` | I advanced, b `amq.aN`, r redstone, s wood railbed | 195 |
| LOCKDOWN_TRAIN | 16 | `IbI / IrI / IsI` | I advanced, b `amq.aN`, r repeater, s wood railbed | 198 |
| SPEED | 32 | `I_I / IsI / I_I` | I H.S. rail, s stone railbed | 201 |
| SPEED_BOOST | 16 | `IrI / IsI / IrI` | I H.S. rail, s stone railbed, r redstone | 204 |
| SPEED_TRANSITION (recipe 1) | 16 | `IrI / IrI / IsI` | I H.S. rail, r redstone, s stone railbed | 207 |
| SPEED_TRANSITION (recipe 2) | 16 | `IsI / IrI / IrI` | same | 208 |
| SPEED_SWITCH | 16 | `IsI / III / III` | I H.S. rail, s stone railbed | 211 |
| LAUNCHER | 2 | `IsI / BPB / IsI` | I reinforced rail, s stone railbed, B `"blockSteel"`, P piston | 214 |
| PRIMING | 16 | `IpI / IsI / IfI` | I reinforced rail, s stone railbed, p `amq.aN`, f flint and steel (`up.i`) | 217 |
| JUNCTION | 16 | `III / I#I / III` | I standard rail, # wood railbed | 220 |
| SLOW | 32 | `I_I / I#I / I_I` | I wooden rail, # wood railbed | 223 |
| SLOW_BOOSTER | 16 | `I_I / G#G / IrI` | I wooden rail, G gold ingot (`up.p`), # wood railbed, r redstone | 226 |
| SLOW_SWITCH | 16 | `I#I / III / III` | I wooden rail, # wood railbed | 229 |
| SLOW_JUNCTION | 16 | `III / I#I / III` | I wooden rail, # wood railbed | 232 |
| SWITCH | 16 | `I#I / III / III` | I standard rail, # wood railbed | 235 |
| WYE | 16 | `III / II# / III` | I standard rail, # wood railbed | 238 |
| SLOW_WYE | 16 | `III / II# / III` | I wooden rail, # wood railbed | 241 |
| REINFORCED_WYE | 16 | `III / II# / III` | I reinforced rail, # stone railbed | 244 |
| SPEED_WYE | 16 | `III / II# / III` | I H.S. rail, # stone railbed | 247 |
| DISEMBARK | 16 | `IpI / I#I / IrI` | I advanced, # wood railbed, r redstone, p `amq.aN` | 250 |
| EMBARKING | 16 | `IpI / I#I / IpI` | I advanced, # wood railbed, p ender pearl (`up.bn`) | 253 |
| SUSPENDED | 16 | `ItI / ItI / ItI` | I standard, t wooden tie | 256 |
| DISPOSAL | 16 | `ItI / IPI / ItI` | I standard, P steel plate, t wooden tie | 259 |
| BUFFER_STOP | 16 | `I_I / I#I / IbI` | I standard, # wood railbed, b iron block (`amq.al`) | 262 |
| DETECTOR_DIRECTION | 16 | `IrI / I#I / IsI` | I standard, # wood railbed, r redstone, s `amq.aN` | 265 |
| GATED | 8 | `IgI / I#I / IgI` | I standard, # wood railbed, g fence gate (`amq.by`) | 268 |
| GATED_ONEWAY | 8 | `IgI / G#G / IgI` | I standard, G advanced, # wood railbed, g fence gate | 271 |
| COUPLER | 16 | `I_I / I#I / IcI` | I advanced, # wood railbed, c crowbar (any damage) | 274 |
| DECOUPLER | 16 | `IcI / I#I / I_I` | I advanced, # wood railbed, c crowbar | 277 |
| WHISTLE | 16 | `IyI / I#I / IbI` | I standard, # wood railbed, y `"dyeYellow"`, b `"dyeBlack"` | 280 |
| LOCOMOTIVE | 16 | `IlI / I#I / IlI` | I standard, # wood railbed, l signal lamp | 283 |
| LIMITER | 16 | `IlI / I#I / IlI` | I standard, # wood railbed, l repeater (`up.bb`) | 286 |
| REINFORCED | 32 | `I_I / I#I / I_I` | I reinforced, # reinforced railbed | 289 |
| REINFORCED_BOOSTER | 16 | `I_I / I#I / IrI` | I reinforced, # reinforced railbed, r redstone | 292 |
| REINFORCED_JUNCTION | 16 | `III / I#I / III` | I reinforced, # reinforced railbed | 295 |
| REINFORCED_SWITCH | 16 | `I#I / III / III` | I reinforced, # reinforced railbed | 298 |

Track recipes total: 42 (count in section 10). Track recipe for SPEED_TRANSITION has 2 shapes; no other track has 2.

Tracks with no recipe in this list (no `registerRecipe` line): ELEVATOR track is in section 1.10, and track types with `getItem()` null skip recipes.

---

## 9. External recipes (need another mod, one line each)

- Iron Gear (`ItemGear` line 73): output is BuildRust's iron gear; needs BuildRust `stoneGearItem`.
- Gold-Plate Gear (`ItemGear:76`) and Steel Gear (`ItemGear:77`): need BuildRust stone gear.
- IC2 Energy Loader (`ModuleIC2:41`), Energy Unloader (`ModuleIC2:47`): IC2 items through `EnumMachineGamma.ENERGY_*`; shapes not read (UNSURE).
- IC2 Energy Detector (`ModuleIC2:113-114`): `"ingotTin"` ore dict; needs IC2 or another tin source.
- IC2 Batbox, MFE, MFSU Carts (`ModuleIC2:122,132,142`): shape `E / M`, E = IC2 batbox/MFE/MFSU, M = minecart (`up.az`); shapeless back to minecart (`ModuleIC2:123,133,143`).
- Rubber wood coke (`ModuleFactory:51`): IC2 rubber wood.
- Forustry Fertilizer (`ModuleWorld:37`): Forustry item.
- Forustry carpenter tie (`ModuleFactory:362`): `carpenterManager.addRecipe(40, creosote 750 mB, null, Wooden Tie, "###" with slabWood)`.
- Forustry bottler and squeezer (`ForustryLiquidAdapater:33,61,63`): liquid container recipes, adapters only.
- Locomotive painting recipe (`ModuleLocomotives:77-78`): custom `LocomotivePaintingRecipe`, rules not read.
- Rotor repair (`ModuleEnergy:155`): custom `RotorRepairRecipe`, rules not read.

---

## 10. Counts

Counted from call sites in `modules`, `items` and `blocks` (grep, this session). A call inside a loop expands to several recipes.

| Kind | Call sites | Recipes |
|---|---|---|
| Crafting table, shaped | 174 | about 217: walls 15 (one call, 15 walls), colour metal posts 32 (two calls in a 16-colour loop), tracks 42 |
| Crafting table, shapeless | 19 | 19 |
| Rolling machine | 23 | 23 |
| Furnace smelting | 2 | 2 |
| Coke oven | 3 | 3 |
| Blast furnace | 25 | 25 |
| Rock crusher | 31 | 30 listed plus 1 ore-dict loop (not read) |
| Track recipes | 42 | 42 |

External (section 9) recipes are not in the counts above except where they sit in the same call sites.

## Not read yet

- `ModuleSignals` lines 1-20 (loop over signal types).
- `ModuleFactory:290-298` (ore dict loop into rock crusher).
- `ModuleFactory:308` alternate steel furnace recipe (`registerAltSteelFurnaceRecipe`).
- `ModuleLocomotives:77-78` painting recipe.
- `ModuleEnergy:155` rotor repair rules.
- `ModuleIC2` shapes for energy loader and unloader.
