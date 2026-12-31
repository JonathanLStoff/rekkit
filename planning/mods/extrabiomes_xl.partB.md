# ExtrabiomesXL 3.11.0 (MC 1.4.7): part B, Fabrica, Amica, shared wiring

Scope: module fabrica (planks, wood slabs, wood stairs, red rock slabs and stairs, wall, recipe manager, scarecrow, paste), the RecipeHandler, ConfigurationHandler, ModuleControlSettings, Element, Module enum, the main class, CommonProxy registrations, module amica (BuildCraft, Forestry, IC2, Thermal Expansion), ForestryModHelper.

Clean room: behaviour written in our own words. Vanilla item and block identities behind obfuscated names are marked "unverified" and must be confirmed against vanilla IDs before porting, never copied from the Java.

Sources: `java-show` on the fabrica and amica classes and the Extrabiomes / Module / config classes. Not read: fabrica `BlockManager` lines 14-130 only partly (planks, wood slab, wood stairs confirmed; the file is 300 lines and the first 13-14 lines of the constant list belong to the cautia manager, which the tool printed first). Not read: `RecipeHandler.writeLogRecipes`, `writeLeafPileRecipes`, `writeLogTurnerRecipe`, `writeCrackedSandRecipes` (read), `BlockSettings.setToZero`, `CropSapling` bodies, `BiomeSettings` and `DecorationSettings` (other slices).

---

## 1. Shared wiring

### 1.1 Modules and config
- `Module` enum: CAUTIA, FABRICA, AMICA. Each module has a plugin class; `Module.registerModules` instantiates them. Module events: `ModulePreInitEvent` (fabrica preInit), `ModuleInitEvent` (fabrica init).
- `ModuleControlSettings` enum: SUMMA, CAUTIA, FABRICA, AMICA. Category `module_control`. Key per module: `<name>.enabled` (lowercase name, so `fabrica.enabled`, `amica.enabled`, and so on). Default `true` for all four. Comment comes from the language key `config.<NAME>.comment`.
- `ConfigurationHandler.init(file)`: loads, in order, BiomeSettings, DecorationSettings, BlockSettings, ItemSettings, ModuleControlSettings; then saves. Any exception is logged as "had a problem loading its configuration" and the file is still saved.
- Module enabling only checks `Module.enabled`. Plugins check `Extrabiomes.proxy.isModLoaded(<mod>)` before doing anything.

### 1.2 Creative tab
- One tab for the whole mod, label key `extrabiomesTab`. Every block and item in this slice is added to it. Proposed port: the tab `rustybiomes_xl`.

### 1.3 Element registry (`lib/Element`)
Enum of named stacks, filled at runtime by other modules (`set`, `get`, `isPresent`). Entries used in this slice: RED_COBBLE, RED_ROCK, RED_ROCK_BRICK, TINY_CACTUS, LOG_ACACIA, LOG_FIR, LOG_HUGE_FIR_NE/NW/SE/SW, LOG_HUGE_OAK_NE/NW/SE/SW, LOG_HUGE_REDWOOD_NE/NW/SE/SW, CRACKEDSAND, HYDRANGEA, FLOWER_ORANGE, FLOWER_PURPLE, FLOWER_WHITE, TOADSTOOL, LEAFPILE, LOGTURNER, ROOT and others (summa, cautia). Port: a plain map from name to stack, read by the recipes. Missing entries disable the recipe that needs them, no crash.

### 1.4 Blocks and items: config IDs
BlockSettings (`lib/BlockSettings`): each entry has a default ID and a key built by `idKey()` (format unverified). Load is `getBlock` for normal blocks; `getTerrainBlock` for CRACKEDSAND and REDROCK (not in this slice).

Cascade rules (important for the port):
- If PLANKS loads as 0 (disabled), WOODSLAB, DOUBLEWOODSLAB, FIRSTAIRS, REDWOODSTAIRS and ACACIASTAIRS are all set to 0.
- If REDROCK loads as 0, REDROCKSLAB and WALL are set to 0.
- Quarter logs, wood slabs and red rock slabs each have a one-time "cleared" flag. The red rock slab cleanup reuses the wood slab flag (see oddities).

Fabrica block default IDs (block IDs in the 2200s range, shared with the other modules):

| BlockSettings | Default ID |
|---|---|
| PLANKS | 2215 |
| WOODSLAB | 2216 |
| DOUBLEWOODSLAB | 2217 |
| REDWOODSTAIRS | 2218 |
| FIRSTAIRS | 2219 |
| ACACIASTAIRS | 2220 |
| REDROCKSLAB | 2206 |
| DOUBLEREDROCKSLAB | 2222 |
| REDCOBBLESTAIRS | 2223 |
| REDROCKBRICKSTAIRS | 2221 |
| WALL | 2210 |

ItemSettings (`lib/ItemSettings`): LOGTURNER 12870, SCARECROW 12871, PASTE 12872 (defaults; the config key format is unverified). Fabrica creates an item only when its ID is greater than 0.

### 1.5 Registration calls used by fabrica
- `proxy.registerBlock(block)` (default item), `registerBlock(block, itemClass)` (custom item class, used for the planks with `MultiItemBlock`, the slabs with `ItemWoodSlab` / `ItemRedRockSlab`, and the wall with `MultiItemBlock`).
- `setBlockHarvestLevel(block, toolClass, level)`: planks axe 0, wood slabs axe 0, wood stairs axe 0, red rock slabs pickaxe 0, red cobble and red rock brick stairs pickaxe 0, wall pickaxe 0.
- `registerOre(name, stack)`: names listed in section 3.
- `registerFuelHandler`: wood slabs.
- `registerWorldGenerator`: not used by fabrica.
- `postInitEvent(BlockActiveEvent.X)`: each block posts one event after registration. RecipeManager listens to these events to add recipes. Port: a plain call after registering each block, in the same order (the planks event must come before any dependent stairs and slab event).

### 1.6 Creation and lifecycle
- `BlockManager.preInit` creates every block whose ID is greater than 0 (`create`). `BlockManager.init` then calls `prepare` on each created block (names, harvest level, registration, event).
- Fabrica preInit: calls `BlockManager.preInit`, reads the scarecrow and paste IDs, and if the scarecrow ID is greater than 0 registers scarecrow rendering on the client.
- Fabrica init: calls `BlockManager.init`. Then, if the scarecrow ID is greater than 0, creates the scarecrow item (icon index 96 on the mod sprite sheet), registers the entity, and adds its recipe. Then, if the paste ID is greater than 0, creates the paste item (icon index 111), its recipes, and a smelting recipe. The paste recipes only run when the TINY_CACTUS element is present.
- Entity registration: `findGlobalUniqueEntityId`, then `registerEntityID(class, name, id)`, then `registerEntity(class, name, mod, id, trackingRange 300, updateFrequency 2, sendVelocityUpdates true)`.

---

## 2. Fabrica blocks

All fabrica blocks use the mod sprite sheet (`extrabiomes/extrabiomes.png`, 256x256, 16x16 cells, so cell N is column N mod 16, row N div 16). Sounds are not set by fabrica code: the base class sound is used (unverified, most likely wood for the wood blocks and stone for red rock; confirm vanilla base classes before porting). Light level: none set (0). Stack size: the default 64 (unverified, the base item class is not set).

### 2.1 Planks (`PLANKS`, default ID 2215)
- Proposed id: `fabrica_planks`. Shown names: "Redwood Planks", "Fir Planks", "Acacia Planks" (names come from the language files, which are not part of this slice; the key prefix is `extrabiomes.planks`).
- Metadata: 0 = REDWOOD, 1 = FIR, 2 = ACACIA. Metadata 3 and above is not used.
- Shape: full cube. Opaque.
- Hardness 2.0, resistance 5.0. Tool: axe, harvest level 0.
- Burn: encouragement 5, flammability 20. Fuel value: none set (not a fuel handler item).
- Sprites: cell 128 (redwood), 129 (fir), 130 (acacia), used on all six sides (the same sprite per metadata; `metadata & 7` is not used for the cell selection beyond the type list).
  Note: `a(side, metadata)` returns `128 + metadata` for every side (so the sprite is the same on all faces). Port the same.
- Creative tab: the mod tab. Creative list: all three metadata values.
- Ore dictionary: `plankWood`, the whole block with wildcard metadata (-1).
- Buildcraft facades: one facade entry per plank metadata (see section 4.1).

### 2.2 Wood slabs (`WOODSLAB` 2216 single, `DOUBLEWOODSLAB` 2217 double)
- Proposed ids: `fabrica_wood_slab` (single) and `fabrica_wood_slab_double` (double). Both use the item class with a custom name: `extrabiomes.woodslab.<type>` (type lowercased: redwood, fir, acacia).
- Metadata: 0 = REDWOOD, 1 = FIR, 2 = ACACIA, masked with `& 7`.
- Shape: half block (the slab base class, height half). Not opaque for the single slab (opacity set to 0 with `h(0)`).
- Hardness 2.0, resistance 5.0. Tool: axe, harvest level 0.
- Burn: encouragement 5, flammability 20. Fuel: a fuel handler gives 150 ticks of burn time to each single wood slab item (not to the double slab, which is not an item of the handler's ID).
- Drop: the double slab drops two single slabs of the same metadata. The single slab's drop is 1 of its own metadata. Harvest drops follow the base slab class.
- Sprites: meta 0 -> cell 128, meta 1 -> cell 129, meta 2 -> cell 130 (the same on all faces).
- Creative list: the single slab only, all three metadata values (the double slab is not listed).
- Ore dictionary: `slabWood` on the single slab, wildcard metadata.

### 2.3 Wood stairs (`REDWOODSTAIRS` 2218, `FIRSTAIRS` 2219, `ACACIASTAIRS` 2220)
- Proposed ids: `fabrica_stairs_redwood`, `fabrica_stairs_fir`, `fabrica_stairs_acacia`.
- Model: copies the planks block of the same type (`Stuff.planks` metadata for REDWOOD, FIR, ACACIA). Shape and sprites come from the copied block (stair shape).
- Opacity 0 (`h(0)`).
- Hardness and resistance: not set in this code; they come from the base stair class (unverified). Tool: axe, harvest level 0.
- Burn: encouragement 5, flammability 20.
- Ore dictionary: `stairWood` on each.
- Creative tab: the mod tab.

### 2.4 Red rock slabs (`REDROCKSLAB` 2206, `DOUBLEREDROCKSLAB` 2222)
- Proposed ids: `fabrica_red_rock_slab` and `fabrica_red_rock_slab_double`. Names: `extrabiomes.redrockslab.<type>` (types: redcobble, redrock, redrockbrick).
- Metadata: 0 = RED COBBLE, 1 = RED ROCK, 2 = RED ROCK BRICK (masked with `& 7`).
- Shape: half block. Opacity 0.
- Hardness 2.0, resistance 10.0. Tool: pickaxe, harvest level 0.
- Burn: none (no burn properties set).
- Sprites: red cobble -> cell 12 on all faces. Red rock -> cell 14 on top and bottom (side index below 2), cell 13 on the sides. Red rock brick -> cell 11 on all faces.
- Drop: the double slab drops 2 singles of the same metadata.
- Creative list: single slab only, three metadata values.
- Note: the slab's item class (`ItemRedRockSlab`) uses the single and double block pair to show the correct name.

### 2.5 Red rock stairs (`REDCOBBLESTAIRS` 2223, `REDROCKBRICKSTAIRS` 2221)
- Proposed ids: `fabrica_stairs_red_cobble`, `fabrica_stairs_red_rock_brick`.
- Model: copies the red cobble block (metadata 0) and the red rock brick block (metadata 2) from the red rock block. Tool: pickaxe, harvest level 0.
- Opacity 0, hardness from the base class (unverified).
- Ore dictionary: `stairWood` is NOT registered for these two (only the wood stairs are). Port as is.

### 2.6 Wall (`WALL` 2210)
- Proposed id: `fabrica_wall_red_cobble`. Name `extrabiomes.wall`.
- Single type: RED_COBBLE, metadata 0.
- Shape: wall (base wall class, post plus connections). Can have a torch placed on top (returns true).
- Sprite: cell 12 on all faces.
- Tool: pickaxe, harvest level 0. Hardness from the base class (unverified).
- Item: `MultiItemBlock` (one metadata, so one listed item).
- Creative list: one stack.

### 2.7 Red rock block (not in this slice)
RED_ROCK / RED_COBBLE / RED_ROCK_BRICK are the metadata of the block class `BlockRedRock` (owned by the cautia slice). The fabrica recipes depend on it (section 3). Its registered block ID is the REDROCK entry (terrain), not this slice.

---

## 3. Recipes (fabrica and the RecipeHandler part)

All recipes are added through the proxy `addRecipe`. Results are shown as `count x item (metadata)`. "Pattern" is the shaped grid, rows top to bottom, space = empty.

### 3.1 Recipe manager (event driven)
The recipe manager adds recipes when a block's post-init event fires. Each recipe that uses a plank, a red cobble or a red rock item is added only if that ingredient was registered earlier (`isPresent`). Log lists (acacia, fir, oak, redwood) are filled by other code (`ore dictionary` logs; source not in this slice, unverified).

**Planks (shapeless, one recipe per log in each list):** result 4 planks of the type.
- Each acacia log -> 4 acacia planks (metadata 2).
- Each fir log -> 4 fir planks (metadata 1).
- Each redwood log -> 4 redwood planks (metadata 0).
- Each oak log -> 4 vanilla oak planks (vanilla planks block, not a fabrica block).

**Wood stairs (shaped, result 4 stairs):** pattern `"r  "`, `"rr "`, `"rrr"`, where `r` is the planks item of the type (acacia, fir, redwood).

**Wood slabs (shaped, result 6 slabs):** pattern `"ppp"` (one row), `p` = planks of the type. One recipe per type: acacia, fir, redwood.

**Red cobble stairs (shaped, result 4):** pattern as above, `r` = red cobble.

**Red rock brick stairs (shaped, result 4):** pattern as above, `r` = red rock brick.

**Red rock (shapeless, result 4 of a vanilla item "up.aI" (unverified identity)):** ingredients red cobble + 3 of a vanilla item "up.ax" (unverified identity).

**Red rock brick (shaped, result 4 red rock brick, metadata 2):** 2x2 pattern `"rr"`, `"rr"`, `r` = red rock.

**Red rock smelting:** input red cobble block (metadata 0), output red rock (metadata 1), 0.1 experience.

**Red rock slabs (shaped, result 6 each):** pattern `"rrr"`, one recipe per type:
- red rock (metadata 1) from red rock,
- red cobble (metadata 0) from red cobble,
- red rock brick (metadata 2) from red rock brick.

**Wall (shaped, result 6 walls):** pattern `"ppp"`, `"ppp"`, `p` = red cobble.

**Scarecrow (shaped, result 1 scarecrow item), only if the scarecrow item exists:**
- Pattern: row 1 `" p "`, row 2 `"sms"`, row 3 `" s "`.
- `p` = vanilla block (identity unverified, id "bd").
- `m` = vanilla block (identity unverified, id "bu").
- `s` = stick (vanilla item "up.D", most likely the stick).

**Paste (shapeless, result 1 paste):**
- One recipe: a vanilla item (identity unverified, id "aY" on a block) -> 1 paste.
- One recipe: 4 tiny cactus (Element TINY_CACTUS) -> 1 paste. Both only if the TINY_CACTUS element is present.
- Smelting: the paste item (metadata 0) -> 1 dye of metadata 2 (green), 0.2 experience. Dye metadata 2 is the green dye in vanilla (unverified against this build's ID table).

### 3.2 RecipeHandler (`handlers/RecipeHandler`)
Runs `init` once:
1. Log turner recipe (not read, see gaps).
2. Cracked sand: shapeless, result the vanilla block "amq.H" (identity unverified; probably sand), 1 cracked sand Element + 1 vanilla item "up.ax" -> 1 result block.
3. Log recipes (not read).
4. Flowers, shapeless, each produces dye:
   - HYDRANGEA -> dye metadata 12 (light blue), 1 item.
   - FLOWER_ORANGE -> dye metadata 14 (orange).
   - FLOWER_PURPLE -> dye metadata 5 (purple).
   - FLOWER_WHITE -> dye metadata 7 (light gray).
   - TOADSTOOL -> two shapeless recipes, each result vanilla item "up.F" (identity unverified), from "amq.ai" or "amq.aj" plus 2 TOADSTOOL plus vanilla item "up.E" (unverified).
5. Leaf pile (not read).

---

## 4. Amica (plugins, each only when the named mod is loaded)

### 4.1 BuildCraft (`BuildcraftPlugin`, mod id "BuildCraft|Energy")
- preInit: if `BuildCraft|Energy` is loaded, creates the BuildCraft API object. Any failure logs and leaves the API absent.
- init: if the API is present, adds the oil generator as a world generator (only if the API reports that world modification is on).
- postInit: clears the API.
- **Facades.** Fabrica and cautia register facades through `FMLInterModComms` messages to `BuildCraft|Transport`, message "add-facade", body `"<id>@<metadata>"`. Facades added by fabrica:
  - each planks metadata (redwood 0, fir 1, acacia 2),
  - and quicksand (cautia, metadata 0).
  No facade for slabs, stairs, walls or red rock is added in this slice.
- **Oil.** `OilGenerator`, per chunk: if the biome is mountain desert or wasteland, and a random float is above 0.97 (3 chance in 100 per chunk), it picks a random start offset (2..11 in x and z) in the chunk. It scans from height 128 down to 66 at that column for the first non-air block. If that block is vanilla sand (id "amq.H", unverified) or the wasteland's surface block, it asks BuildCraft to generate a surface deposit with radius 3 at that spot. Failures are logged and ignored.
- Deposit generation calls BuildCraft's own method; the method signature changed between versions (with or without a `Random`), so the port needs the one that fits its BuildCraft target.

### 4.2 Forestry (`ForestryPlugin`, mod id "Forestry")
Only active if Forestry is loaded and the reflection lookups succeed. On a failure the plugin disables itself (static flag).
- preInit: looks up Forestry's item and block getters, the fermenter and carpenter managers, the windfall logger list, arboreal crops, plain flowers, leaf block list, backpack item lists, and the fermenter and carpenter add-recipe methods.
- init: in this order: add saplings, add basic flowers, add globals (leaves), add backpack items, add recipes.
- **Saplings.** Soil block "soil" from Forestry (if present) becomes a valid tree soil; the sapling block reads it as its forestry soil id. An arboreal crop provider is added. Each sapling is sent to Forestry as a farmable arboreal sapling (message "add-farmable-sapling", body `farmArboreal@<id>.<metadata>`).
- **Basic flowers.** Each entry of `ForestryModHelper.getBasicFlowers()` goes into Forestry's plain flowers list.
- **Leaves.** Each leaf stack in `ForestryModHelper.getLeaves()` goes into Forestry's leaf block id list.
- **Backpacks.** Forester backpack gets the forester list from the helper; digger backpack gets the digger list. Quicksand (cautia) is added to the digger backpack.
- **Fermenter recipes** (for each sapling in `ForestryModHelper.getSaplings()`, only if Forestry's fermenter method and item lookup exist): 800 cycles each, three recipes:
  - sapling, 1.0x, biomass liquid -> the vanilla block "amq.E" (identity unverified, probably water) at 1 unit,
  - sapling, 1.5x, biomass -> "juice" liquid,
  - sapling, 1.5x, biomass -> "honey" liquid.
- **Carpenter recipe:** 10 cycles, 3000 units of the vanilla block "amq.E" liquid (probably water), a shaped pattern with `#` = red cobble, result 4 of the vanilla item "up.aI" (same unverified item as the red rock recipe).
- **Cultivation (CropProviderSapling / CropSapling).** Arboreal crop provider: a germling is a sapling per `ForestryModHelper.isGermling`. Planting uses the forestry soil; harvest walks the tree trunk from the top (`getNextPosition`) and returns logs and leaves (details in `CropSapling.doHarvest`, not read: unverified).
- **Windfall** drops are returned from the provider (`getWindfall`, body not read: unverified).

### 4.3 IC2 (`IC2Plugin`, mod id "IC2", name "IndustrialCraft 2")
- Called in init after the API is present: adds biome bonuses (humidity and nutrients) through the IC2 API.
- Bonus table (humidity, nutrients):
  - Green swamp: 2, 2.
  - Autumn woods, birch forest, forested hills, forested island, pine forest, rainforest, redwood forest, redwood lush, temperate rainforest, woodlands: 1, 1.
  - Extreme jungle, mini jungle: 1, 2.
  - Mountain desert, mountain ridge, wasteland: 0, 0.
- Biome lookup uses the mod's biome settings (in another slice).

### 4.4 Thermal Expansion (`ThermalExpansionPlugin`, mod id "ThermalExpansion")
- Active when the API is present (set in preInit/init). Adds sawmill recipes (log -> planks), each output with the planks from fabrica:
  - LOG_ACACIA -> 1 acacia planks (metadata 2).
  - LOG_FIR and the four LOG_HUGE_FIR corners (NE, NW, SE, SW) -> 1 fir planks each (metadata 1).
  - LOG_HUGE_REDWOOD corners (NE, NW, SE, SW) -> 1 redwood planks each (metadata 0).
  - LOG_HUGE_OAK corners (NE, NW, SE, SW) -> 1 vanilla oak planks each.
- Each call goes through `addSawmillLogToPlankRecipe(input, output)` of the API.

### 4.5 ForestryModHelper (`helpers/ForestryModHelper`)
Static registry of stacks, used by the Forestry plugin:
- Lists: backpack digger, backpack forester, basic flowers, germlings, leaves, saplings.
- Adders: `addToForesterBackpack`, `addToDiggerBackpack`.
- Registration: `registerBasicFlower`, `registerGermling`, `registerLeaves`, `registerSapling`.
- Predicate: `isGermling(stack)`.
- Port: a plain shared list per category in `rekkit_core`, filled by the owning mods, read by the Forestry glue.

---

## 5. Scarecrow (fabrica, item and entity)

### 5.1 Item
- Proposed id: `fabrica_scarecrow`. Name key: `extrabiomes.scarecrow`.
- Icon: cell 96 on `extrabiomes/extrabiomes.png` (set by the item's `c(96)` call, the icon index).
- Creative tab: the mod tab.
- Stack size: not set (the default for a non-stackable tool-like item, unverified; the item is not damageable here).
- Use: right-click on the side of a block (the item handler, `onItemUse`):
  1. Does nothing on the client (returns true).
  2. Computes the target position one block away on the clicked side.
  3. Yaw is random (0 to 360 degrees). The entity is placed at the target block's centre in x and z (plus 0.5), at y plus an offset.
  4. The offset is 0.5 when the clicked block is a fence-type block (IDs "amq.bc" on the top face, or "amq.bE" on any face; see oddities), otherwise 0.
  5. If the entity is created, the item stack is reduced by one unless the player is in creative mode.
  6. Returns true in every case (the click is always consumed).
- Entity creation uses the entity registry by name; if the name is not registered nothing is spawned and the stack is kept.

### 5.2 Entity (`EntityScarecrow`)
- Proposed id: `fabrica_scarecrow` (entity). Tracking range 300, update frequency 2, velocity updates on (from registration).
- Texture: `/extrabiomes/scarecrow.png` (128x64, see section 7).
- Flags: `m = true` (meaning not identified; unverified). Does not move: all AI apart from looking is removed (see AI).
- **AI.** Four tasks, priority 7:
  1. Watch the nearest player within 50 blocks.
  2. Watch the nearest living entity (the base living class) within 50 blocks.
  3. Watch the nearest entity of a third class (unverified, probably an animal or villager class) within 50 blocks.
  4. Idle look-around.
  The entity does not flee, attack or avoid anything. Whether mobs or animals react to it: **not in this code** (no avoidance task), so the scarecrow does not scare crows or animals by logic here. See oddities.
- **Health.** The constructor does not set health. The max health comes from the base living class (unverified). The value `5` returned from one overridden method is probably the experience drop (unverified, not health).
- **Hitbox.** Not set by the scarecrow. It inherits the base living class size (unverified; most likely the standard 0.6 wide by 1.8 tall).
- **Placement.** Placed by the item on any block face (section 5.1). It is not a block; it is an entity that stands on the ground.
- **Breaking.** There is no code to break it back into an item. The entity is killed by the normal entity damage path. Drops on death (see below). Port: decide at implementation; the source gives no item return.
- **Drops on death** (`dropFewItems`):
  - 3 sticks (vanilla stick "up.D").
  - 1 vanilla block "amq.bu" (identity unverified).
  - 1 vanilla block "amq.bd" (identity unverified).
  The drops are fixed (no looting or fortune).
- Other overrides (names unverified in this slice): one returns false (probably "can despawn / can be pushed"), one returns true (probably "persist"), one returns the input unchanged (sound-to-volume or damage reduction, unverified), the three sound-name hooks return nothing (no sounds), and an overridden method returns 0.0 for an attack or movement-related value (unverified).

### 5.3 Model (`ModelScarecrow`)
Texture size 128 x 64. All parts use mirrored UV. Rotation point `(x, y, z)` is in model units (16 units = 1 block). Box origin is relative to the rotation point.

| Part | Texture offset (u, v) | Box origin | Box size (w x h x d) | Rotation point | Angle (rad, x y z) |
|---|---|---|---|---|---|
| leg | (0, 16) | (-1, -29, -1) | 2 x 30 x 2 | (0, 23, 0) | 0, 0, 0 |
| body | (0, 0) | (-4, -4, -4) | 8 x 8 x 8 | (0, 5, 0) | 0, 0, 0 |
| head | (0, 52) | (-3, -6, -3) | 6 x 6 x 6 | (0, 1, 0) | 0, 0, 0 |
| arms | (32, 0) | (-15, -1, -1) | 31 x 2 x 2 | (0, 3, 0) | 0, 0, 0.1 |

- The leg is the single post that reaches from the ground up about 30 units (1 block 14 units, roughly 1.9 blocks tall).
- The arms are a single horizontal beam 31 units long with a 0.1 radian (about 5.7 degree) tilt on z.
- The body and head sit on top of the post.
- Render: `RenderScarecrow` scales the model by 1.25 on all axes before drawing (`preRenderScale`), then draws the standard living renderer. The renderer's constructor takes a shadow size `f` (value passed by the client proxy, not read: unverified).
- No animation: `setRotationAngles` (the render-time pose method) only renders the parts; no walking, no head turn.

---

## 6. Config keys and defaults (this slice)

Category `module_control` (from `ModuleControlSettings`):
- `fabrica.enabled` = true
- `amica.enabled` = true
- `cautia.enabled` = true (not this slice)
- `summa.enabled` = true (not this slice)

Block IDs (BlockSettings, defaults in section 1.4): PLANKS 2215, WOODSLAB 2216, DOUBLEWOODSLAB 2217, REDWOODSTAIRS 2218, FIRSTAIRS 2219, ACACIASTAIRS 2220, REDROCKSLAB 2206, DOUBLEREDROCKSLAB 2222, REDCOBBLESTAIRS 2223, REDROCKBRICKSTAIRS 2221, WALL 2210.

Item IDs (ItemSettings): LOGTURNER 12870, SCARECROW 12871, PASTE 12872.

Key names for the ID entries are built by `idKey()` and the `EnhancedConfiguration` helper. Exact key text: unverified.

---

## 7. Authors, licence and jar contents

### 7.1 Authors (from `mcmod.info`, jar root)
- Mod id `ExtrabiomesXL`, version 3.11.0, MC version 1.4.7, dependency `mod_MinecraftForge`.
- Authors listed: ScottKillen, MisterFiber, TDWP_FTP.
- Credits field: concept and original mod by MisterFiber; some artwork by bonemouse and Delocuro; code contributors Eloraam, mistaqur, SirSengir, bolte-17, allaryin.
- `Credits.txt` (jar root, 1605 bytes): roles for MisterFiber (original developer), ScottKillen (master coder), TDWP_FTW (graphics and blocks; the handle is spelled TDWP_FTP in `mcmod.info` and TDWP_FTW in the text, a mismatch). Thanks to several community members (not reproduced here).
- `Credits.txt` also says the mod uses a modified copy of BuildCraft's OilPopulate source, released under the Minecraft Mod Public License 1.0 (MMPL) by the BuildCraft team.

### 7.2 Licence
- No LICENSE file and no licence field in `mcmod.info`. The only licence statement in the jar is the MMPL notice for the BuildCraft-derived oil code.
- Port consequence: All-Rights-Reserved by default. Port strictly from behaviour, as this document does. The oil generator logic must be re-written from its behaviour, not from the modified BuildCraft file.
- The jar also bundles Forestry API interfaces (`forestry/api/cultivation/`). Do not copy them; port against Forestry's own API or behaviour.

### 7.3 Jar file list (non-class entries, sizes in bytes)
| File in jar | Size | What it is |
|---|---|---|
| `extrabiomes/extrabiomes.png` | 31341 | Main sprite sheet, 256 x 256 px, 16 x 16 cells. Used by fabrica blocks and items (sprite indices above). |
| `extrabiomes/scarecrow.png` | 8674 | Scarecrow model texture, 128 x 64 px. |
| `extrabiomes/eb-logo.png` | 18045 | Mod logo, 200 x 50 px (from `mcmod.info`). Not a gameplay texture. |
| `Credits.txt` | 1605 | Credits text. |
| `mcmod.info` | 715 | Mod metadata. |
| `extrabiomes/lang/en_US.xml` | 5272 | English strings (other languages: de_DE 5433, fr_FR 5534, it_IT 5680, pt_BR 6230, pt_PT 5609, ru_RU 6275). |

The jar holds 215 class files in total (not read in full here; see sections above for the ones in this slice).

Sprite indices used by this slice on `extrabiomes.png` (cell number, meaning in words):
- 96: scarecrow item icon.
- 111: paste item icon.
- 128 / 129 / 130: planks and wood slab sprites (redwood, fir, acacia), all faces.
- 11: red rock brick sprite (slabs).
- 12: red cobble sprite (slabs, wall).
- 13: red rock sprite on the sides of the red rock slab.
- 14: red rock sprite on the top and bottom of the red rock slab.

---

## 8. Oddities and bugs (with port recommendation)

1. **Scarecrow placement precedence bug.** The fence check is `side == 1 && target == bc || target == bE`, so the bE check applies on every face, not only the top. Recommendation: port the intent (a 0.5 height offset when placed on a fence-type block, from the top or on any face), and write the rule explicitly in the ticket. Decide one behaviour; do not copy the precedence accident silently.
2. **Scarecrow does nothing to mobs.** The AI watches players and living things but never avoids them. Any "scares crows" behaviour the original advertises is absent here. Recommendation: the port must follow the contract. If the contract requires scaring, add an avoidance behaviour and record the decision in `planning/classic-bug-policy.md`. Otherwise document that it only looks.
3. **Scarecrow has no way back to an item.** Breaking it gives drops only on death. Recommendation: on break, return the item (the sensible default that avoids accidental loss), and record the decision.
4. **Red rock slab cleanup flag.** The red rock slab branch in the config cleanup checks the wood slab flag (`clearedWoodSlabs`), so disabling one can skip the other. Recommendation: use a separate flag per family.
5. **Dead code in the double wood slab.** Three `new ur(...)` lines create stacks and throw them away. Recommendation: drop them in the port.
6. **Red rock recipes depend on the red rock event order.** Stairs and slabs are only added if the earlier red rock event ran. Recommendation: register red rock before its slabs and stairs in the port, and keep the same order.
7. **Stairs have no stated hardness.** The base stair class sets it; confirm the vanilla value before porting (unverified).
8. **Cracked sand and log turner recipes** are in `RecipeHandler`, read only in part (see gaps). Check the rest before porting.
9. **Recipe ingredients by vanilla ID are unverified.** Several recipes use block or item IDs behind obfuscated names (`bd`, `bu`, `aY`, `up.D`, `up.ax`, `up.aI`, `up.F`, `up.E`, `amq.H`, `amq.E`, `amq.ai`, `amq.aj`). Map each to the vanilla item by behaviour (e.g. the one the scarecrow's sticks and the red rock's 3-of-one-item ingredient imply) before writing the rekkit recipe. Mark each one in the ticket.
10. **Fabrica's planks and slabs use `MultiItemBlock` and custom item classes** for name lookup. The port needs one item per metadata for the planks, the slabs and the wall, so every type shows its own name and counts.
11. **Forestry plugin disables itself on any reflection failure** (static flag). A silent failure leaves saplings unregistered. Recommendation: log it, and in the port, check the Forestry API version up front.
12. **Thermal Expansion sawmill recipes use the planks item only if the planks block exists.** Ensure the port adds them after the planks are registered.

---

## 9. Gaps (not read or unverified)

- `BlockManager` (fabrica): the first lines of the fabrica constant list (before PLANKS) and the stairs ACACIA line after 130 were not confirmed in full; the first 13 lines of the file belong to the cautia manager. Confirmed: PLANKS, WOODSLAB, DOUBLEWOODSLAB, REDWOODSTAIRS, FIRSTAIRS, ACACIASTAIRS, REDROCKSLAB, DOUBLEREDROCKSLAB, REDCOBBLESTAIRS, REDROCKBRICKSTAIRS, WALL.
- `RecipeHandler`: `writeLogRecipes`, `writeLeafPileRecipes`, `writeLogTurnerRecipe` not read.
- `BlockSettings.setToZero` and the exact ID key format: not read.
- `CropSapling.doHarvest` / `getNextPosition` and `CropProviderSapling.getWindfall` / `doPlant`: outline only.
- Base class values (hardness and sound of stairs and walls, the scarecrow's entity size and health, the entity's `m` flag, the value returned by the 5 and 0.0 overrides): unverified.
- Vanilla identities behind the obfuscated item and block names: unverified.
