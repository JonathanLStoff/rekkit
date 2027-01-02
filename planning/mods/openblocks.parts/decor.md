# OpenBlocks: group `decor` (part decor)

Four blocks (flag, sky, trophy, donation station), their block entities, renderers, one GUI, one container, the trophy behaviours and the trophy drop rule. No own registered items: each block's item form is its block item (`ItemFlagBlock`, `ItemSkyBlock`, `ItemTrophyBlock`; the donation station uses the default item block). Source: OpenBlocks 1.7.10-1.6. Java paths are under `assets/decompiled/OpenBlocks-1.7.10-1.6/openblocks/`. Registry in `OpenBlocks.java`: donationStation 513-514, sky 527-534, flag 471-472, trophy 475-476. Recipes in `Config.java`: flag 422-426, trophy none (creative only; `Config.java` 434-436 registers the drop handler), sky 602-611, donation station 561-568. Vanilla names: `planning/mods/openblocks.names.md`.

Port ids (base's list, `openblocks.parts/base.md`): `flag`, `sky`, `trophy`, `donation_station`. Original names `donationStation` and the others as in the registry.

Colour and variant items (decision 6): flag keeps its 16 colours as block state, trophy keeps its 25 kinds as a component, sky keeps normal and inverted as state. One id each; the item list shows every trophy and both skies, but one flag (see each block).

Not checked in this part: display names (the jar's `en_US.lang`, base copies them), the mob skins' texture file names of the 25 trophies (vanilla mob textures; the trophy tickets find them), the GUI texture file, the fog colour's value at run time.

### flag
- Class `BlockFlag` (extends `OpenBlock`), tile entity `TileEntityFlag` (extends `SyncedTileEntity`, no tick: `canUpdate` false), item `ItemFlagBlock` (extends `ItemOpenBlock`). Registry `flag`, textureName `[none]`; the block's icon is vanilla `planks_oak` (`func_149651_a`).
- Material circuits (`field_151594_q`). Not opaque (`func_149662_c` false); never a strong power source (`func_149747_d` false). No collision (`func_149668_a` null). Render mode TESR only: no block model, the tile entity draws it.
- Rotation: six directions (`SIX_DIRECTIONS`), placed on a surface (`SURFACE`), not rotatable with the tool. Inventory orientation XN_YN.
- Shape (`func_149719_a`, from the tile entity's orientation, the face it stands on: `down()`): standing (on the floor, `DOWN`): a 2/16 x 1 x 2/16 post in the centre (`setupDimensionsFromCenter` takes half sizes). On a north/south wall: 2/16 wide in x, 10/16 deep in z. On an east/west wall: 10/16 wide in x, 2/16 deep in z.
- Placement (`canPlaceBlock` / `checkBlock`): orientation XN_YN never. XP_YP needs a fence (`field_150422_aJ`) below, or another flag below that is standing. Every other orientation needs the block on the `down()` face to be solid (`isNeighborBlockSolid`).
- Neighbour update (`func_149695_a`, server): if `checkBlock` fails, the flag breaks and drops (`func_147480_a(..., true)`).
- Tile entity state: `angle` (synced float, the flag's turn in degrees), `colorIndex` (synced byte, `colorIndex & 15` picks the colour).
  - On placement (`onBlockPlacedBy`): colour = the stack's metadata & 15. Angle: `-rotation(side.opposite)` of the clicked face, so 90 on a top face (down gives -90). The player's yaw is only for a flag hanging from a ceiling, which `checkBlock` refuses, so it never happens; a player turns a standing flag by clicking it.
  - Right click on a standing flag, not sneaking, server side: angle += 10.0 degrees, sync, and the click returns false (nothing else runs). Sneaking, or any other flag, returns true.
  - Angle has no wrap in the original (a float that grows by 10 each click). Kept.
- Item `ItemFlagBlock`: use on a block while sneaking does not place (returns false). Use in the air cycles the colour: metadata = (metadata + 1) % 16 (returns a copy). 16 colours, one of them in the item list (no list of its own in BlockFlag, ItemFlagBlock or their parents).
- Colours (`BlockFlag.COLORS`, index = colour, RGB as the original gives): 0 (20,198,0), 1 (41,50,156), 2 (221,0,0), 3 (255,174,201), 4 (185,122,87), 5 (181,230,29), 6 (0,162,232), 7 (128,0,64), 8 (255,242,0), 9 (255,127,39), 10 (255,45,45), 11 (255,23,151), 12 (195,195,195), 13 (163,73,164), 14 (0,0,0), 15 (255,255,255). Names: not in the Java; the port's lang keys come from the jar (base).
- Render (`TileEntityFlagRenderer`): translate to the block centre, rotate by -angle around y. If not standing: rotate 45 degrees around x and translate (0, -0.2, -0.7). Pole: `ModelFlag`, one box 1 x 16 x 1 pixels (1/16 block wide, 1 block tall), texture `textures/models/flagpole.png`. Cloth: one quad 1 x 1 block, double sided (the front and the back, the back at z -0.001), texture `textures/models/flag.png`, tinted with the colour (`glColor3ub` r,g,b).
- Recipe (Config.java 422-426): shaped, 3 flags from `scc` / `sc ` / `s  `: `c` = carpet, any colour (shaped: any metadata, `field_150404_cg`), `s` = `c:rods/wooden` (`stickWood`).
- Settings: none.

### sky
- Class `BlockSky` (extends `OpenBlock`), tile entity `TileEntitySky` (extends `OpenTileEntity`, no tick), item `ItemSkyBlock` (extends `ItemBlock`, `setHasSubtypes`; `getMetadata` = damage). Registry `sky`, textureName `sky_inactive`, unlocalized `sky.normal`.
- Material iron (`field_151573_f`). Metadata bit 0 = inverted (`isInverted`), bit 1 = powered (a redstone signal reached it: the scheduled tick writes it). Item metadata 0 = normal, 1 = inverted; the inverted stack's tooltip adds `openblocks.misc.inverted` (`ItemSkyBlock.addInformation`).
- Active = powered XOR inverted (`isActive`). Active sky is see-through: no model, and no selection outline (`func_149633_g`, the client's outline box, is a zero box). It stays solid: the collision box (`func_149668_a`) and the crosshair's ray are not overridden. Inactive: an ordinary cube (`BlockSkyRenderer`: the standard block draw, only when not active).
- Power (`func_149695_a`, neighbour update, server): if the block's powered state (`hasNeighborSignal`, the powered bit, value 2) differs from the powered bit of the stored state, it schedules a tick 1 tick later. The tick (`func_149674_a`) writes powered | inverted with flags 3 (no other effect). So one redstone signal turns the block active (or inactive when inverted), and the state follows the signal with one tick of delay.
- Map colour (`func_149635_D`): the client's fog colour (`RenderUtils.getFogColor`). Not checked in the engine: see open questions.
- Tile entity: `shouldRenderInPass` for both passes; render distance 65536 (always drawn); no tick.
- Renderer, active (`TileEntitySkyRenderer`): when active, draws a cube the size of the block in the fog colour, and cuts a stencil hole in the world with the stencil bit it allocates from a pool (`StencilSkyRenderer` then draws the sky behind it, once per frame, with the fog set up at -1). The hole lets the sky show through the block. Port: no gap. A mod pipeline with `writes_depth()` and nothing visible (alpha 0), its quads drawn at `RenderLevelStage::AfterSky` (names.md facts): the world behind it fails the depth test and the sky shows through. Its drawing is ticket `decor-sky-draw`.
- Item variants: normal (meta 0) and inverted (meta 1); the creative list shows both (`ItemSkyBlock.getSubItems`).
- Recipes (Config.java 602-611):
  - normal x6: shaped `geg` / `gsg` / `geg`: `g` = `c:glass/colorless` (`blockGlassColorless`), `e` = `minecraft:ender_eye` (`field_151061_bv`), `s` = `minecraft:end_stone` (`field_150377_bs`).
  - flip: shapeless, normal + `minecraft:redstone_torch` gives inverted, and inverted + redstone torch gives normal (two recipes, shapeless on metadata: normal is metadata 0, inverted metadata 1, as in the Java's own use of the stacks).
- Settings: none.

### trophy
- Class `BlockTrophy` (extends `OpenBlock`), tile entity `TileEntityTrophy` (extends `SyncedTileEntity`, ticks on the server), item `ItemTrophyBlock` (extends `ItemOpenBlock`), handler `TrophyHandler` (the drop rule, event bus), behaviours in `openblocks.trophy.*`. Registry `trophy`, no textureName set (the block's icon is not checked).
- Material rock (`field_151576_e`). Not opaque. Collision box 0.2..0.8 x, 0..0.8 y, 0.2..0.8 z. Selection box the same, up to y 1.0. Rotation: four directions. Render mode BOTH (block plus tile entity draw).
- No recipe. Creative only (its item is given by the creative list: `ItemTrophyBlock.getSubItems` gives one stack per trophy, all 25). Drops are the only source: the drop rule below.
- Tile entity state: `trophyIndex` (synced enum, saved as an int, its place in the list of kinds from Wolf 0 to Pig 24; default `PigZombie`, 5), `cooldown` (int, saved in NBT as `cooldown`).
  - Placement (`onBlockPlacedBy`): the trophy is read from the stack's NBT `entity` (name of the enum); cooldown is read from the stack's NBT `cooldown` if present.
  - Tick (server, every tick): run the trophy's tick behaviour (none of the 25 has one), then cooldown -= 1 while > 0.
  - Click (`onBlockActivated`, server): play the mob's living sound at the block (`playSound`, only for living mobs), then if cooldown <= 0: cooldown = the behaviour's return value (0 when it returns nothing). Returns true, so the click is used by the block.
  - Harvest (`suppressNormalHarvestDrops` true): drops the trophy item with the current cooldown written into its NBT. Pick block gives the trophy item. So a trophy keeps its cooldown when it is picked up and placed again (the classic behaviour, not a dupe: the item comes back once).
- Item (`ItemTrophyBlock`): the stack holds NBT `entity` = trophy name. Display name: `entity.<Trophy>.name` inside the item's name key `…entity.name` (base's lang).
- Renderer (`TileEntityTrophyRenderer`): if a trophy is set, draws the mob's own model at the block centre: translate y + vertical offset + 0.2, turn by the facing angle, scale by the trophy's scale, then the mob's renderer is called on a dummy entity of that type (the mob's skin and model come from the mob). Item renderer (`ItemRendererTrophy`): draws the block in the inventory (`getInventoryRenderMetadata(0)`), then the trophy model at (0, -0.5, 0) turned 270 degrees; in hand the item is moved to (0.5, 0.7, 0.5) first.
- Port: the engine bakes the vanilla mobs' own model layers (`bake_layer`) and draws them with `model_part`, so no boxes were written. Items show model files, which a test writes from the same drawing (`hooks/src/decor/trophy_item_models.rs`). The rest of this line is the older plan: boxes drawn by `block_entity_submit` with `model` (`BlockEntityDrawContext`, one standalone model per kind; `rekkit_hooks::model_box` turns the boxes into quads). Per trophy: the scale and offset of the table below. Five ticket groups of five mobs write the boxes.

Table of the 25 trophies (name, scale, vertical offset, behaviour, cooldown ticks returned on a click):

| Trophy | Scale | Y offset | Click behaviour | Cooldown |
|---|---|---|---|---|
| Wolf | 0.4 | 0 | none | 0 |
| Chicken | 0.4 | 0 | drops one egg (`field_151110_aK`), sound `mob.chicken.plop` | 10000 |
| Cow | 0.4 | 0 | drops one leather (`field_151116_aA`) | 20000 |
| Creeper | 0.4 | 0 | explosion, power 2.0, at the block, the player as source | 0 |
| Skeleton | 0.4 | 0 | an arrow (damage 0.1) from the block's top (y+1) upward at speed 1.0 (40 is only the upward part of its direction, beside random -5..+4 in x and z, `nextInt(10) - 5`; spread 6), sound `random.bow` | 0 |
| PigZombie | 0.4 | 0 | drops one gold nugget (`field_151074_bl`) | 20000 |
| Bat | 1.0 | -0.3 | none | 0 |
| Zombie | 0.4 | 0 | none | 0 |
| Witch | 0.35 | 0 | the player gets blindness (`field_76440_q`, id 15) for 70 ticks at amplifier 1; chat line `openblocks.misc.get_witched` | 0 |
| Villager | 0.4 | 0 | none | 0 |
| Ozelot | 0.4 | 0 | none (the mob is made tamed when the dummy is created) | 0 |
| Sheep | 0.4 | 0 | none | 0 |
| Blaze | 0.4 | 0 | the player is set on fire for 4 seconds | 0 |
| Silverfish | 0.4 | 0 | none | 0 |
| Spider | 0.4 | 0 | none | 0 |
| CaveSpider | 0.4 | 0 | the player gets poison (`field_76436_u`, id 19) for 200 ticks at amplifier 3 | 0 |
| Slime | 0.6 | 0 | none (the dummy is size 1) | 0 |
| Ghast | 0.1 | 0.3 | none | 0 |
| Enderman | 0.3 | 0 | an ender pearl owned by the player, from the block centre, with random x and z velocity (gaussian), up 1.0 | 10 |
| LavaSlime | 0.6 | 0 | none (the dummy is size 1) | 0 |
| Squid | 0.3 | 0.5 | at the player's head cell (floor of y + 1), water is placed if that cell is air; in the Nether (`field_76575_d`) it plays `random.fizz` instead | 10 |
| MushroomCow | 0.4 | 0 | brown mushroom (`field_150338_P`) placed in each of the 9 cells of the 3 x 3 square at the block's own level, where the cell is air and the mushroom can stay | 100 |
| VillagerGolem | 0.3 | 0 | none | 0 |
| SnowMan | 0.4 | 0 | snow layers (`field_150431_aC`) with a random metadata 0..3 in each of the 9 cells of the 3 x 3 square where the cell is air and the snow can stay | 10 |
| Pig | 0.4 | 0 | drops one porkchop (`field_151147_al`) | 20000 |

- Default scale 0.4 and offset 0 where the table says so. The skeleton, creeper, witch, blaze, cave spider and squid rows are the click effects; nothing else runs on a tick.
- Mushroom cells: 3 x 3 square, height as the block. Snow: 3 x 3 square, height as the block. Both bounded (9 cells).

### trophy drop rule (`TrophyHandler`)
- On a living entity's drops (`LivingDropsEvent`, server): only when the entity was recently hit by a player (`recentlyHit`) and the world's `doMobLoot` game rule is on.
- Chance: the formula `Config.trophyDropChanceFormula` (default below) gives a result; a trophy drops when the result is above 0. Symbols: `looting` (the looting level), `chance` (= `trophyDropChance`, default 0.001), `specialDrop` (not used by the default).
- Default formula as plain arithmetic: with `bias` = rand / 4 (uniform 0..0.25) and `selection` = rand (uniform 0..1), a trophy drops when `(looting + bias) * 0.001 - selection > 0`. Its chance: `(looting + 0.125) * 0.001`, because `bias` averages 0.125 (exact while the value stays under 1; for looting 0 it is 0.000125, for looting 3 it is 0.003125).
- The drop: the mob's trophy stack (its name in the 25 table), an item entity with pickup delay 10, added to the event's drops. Only mobs whose entity name is one of the 25 get a trophy (`TYPES` keyed by enum name, which is the entity name).
- Fallback: the formula evaluator's failure case uses the same arithmetic with Java randoms; the port uses the engine's random.

### donation_station
- Class `BlockDonationStation` (extends `OpenBlock`), tile entity `TileEntityDonationStation` (extends `OpenTileEntity`, `IHasGui`, `IInventoryProvider`), container `ContainerDonationStation`, screen `GuiDonationStation` (176 x 172, title key `openblocks.gui.donationstation`), renderer `TileEntityDonationStationRenderer`. Registry `donationStation` (port id `donation_station`), textureName `donationstation`.
- Material rock (`field_151576_e`). Not opaque. Rotation: four directions. Selection box 0.2..0.8 x, 0.25..0.85 y, 0.2..0.8 z. Render mode TESR only: the block has no model of its own, the piggy is the drawing.
- Tile entity: one input slot (`Slots.input`), inventory name `donationstation`, saved and loaded in NBT. `canOpenGui` always true. No tick.
- Container: one slot at (30, 30) for the input; the player's inventory at y 90.
- Renderer: `ModelPiggy` (64 x 64, texture `textures/models/piggy.png`, the standing piggy of the block). Translate to (x + 0.5, y + 1.0, z + 0.5), turn 180 degrees around x, then turn by minus the facing angle around y. Piggy boxes (1/16 block per pixel, pivots in pixels): body 10 x 10 x 11 at (-5, 2, -5); head 7 x 7 x 3 at (-3.5, -2, -3) pivot (0, 4, -5); snout 4 x 4 x 1 at (-2, 0, -4), same pivot; two ears 3 x 3 x 1 with tilts (0.436, -0.052, ±0.611) at pivot (0, 4, -5); four legs 3 x 5 x 3 with pivots (-3, 11, 3), (-3, 11, -3), (3, 11, -3), (3, 11, 3) and tilts (0, 0, 0.122), (0, 0, 0.122), (0, 0, -0.227), (0, 0, -0.175); tail 1 x 3 x 2 pivot (0, 1, 5), turn (0, 0.262, 0.227).
- GUI (`GuiDonationStation`): label with the mod name at (55, 31), width 100; authors label at (55, 42), width 200, scale 0.5, joined with `,`; a button at (31, 60), 115 x 13, text `Donate to the author`. Each frame: with an item in the slot, the mod name is the item's mod (its id's namespace, `ModIdentifier`), or `Vanilla / Unknown` when there is none; the authors come from the mod's metadata; with no item, all three are empty and the button is off. The button's click opens the mod's donation address (`DonationUrlManager`, through `Desktop.browse` or the confirm screen).
- Port: the donation station opens no web address (groups decision). The screen keeps its layout: the name, the authors and the button. The button stays at (31, 60), 115 x 13, and its text says that no address is opened (decor's own lang key); clicking it does nothing. See open question 3 for the authors.
- Donation URL table (`DonationUrlManager`, 40 mod ids to addresses, plus the `donateUrl` IMC at Config 421-431): not ported.
- Recipe (Config.java 561-568): shaped, 1 donation station from `ppp` / `pcp` / `ppp`: `p` = `minecraft:porkchop` (`field_151147_al`), `c` = `c:chests/wooden` (`chestWood`).
- Loot: `loot/donationStation` (`donationStationLoot`, default false): when on, a chest entry of one station, weight 2, min 1, max 1 (Config.java 561-567; the insert is decor's own: the donation_station ticket adds the chest entry through `loot_table_load` when the setting is on).
- Settings: `loot/donationStation` is decor's own (base's table lists it under decor).

## Hooks and host calls (`make hook-find`)

| Need | Hook or host call | Blocks |
|---|---|---|
| Draw a tile entity (flag cloth and pole, piggy) | `block_entity_submit` (block_entity part, client); `model_part` and `block` (`BlockEntityDrawContext`) | flag, trophy, donation_station |
| Trophy mobs (the vanilla model layers under the block's pose) | `bake_layer`, `model_part` (host `BlockEntityDrawContext`), inside `block_entity_submit` | trophy |
| Active sky: see-through and its cube | mod pipeline with `writes_depth()` at `RenderLevelStage::AfterSky` (names.md facts) | sky |
| Draw distance of a tile entity | `block_entity_view_distance` (block_entity part, client; 64 unless answered) | sky (65536 in the original: always drawn; port answers large) |
| Right click on a block with no tool (trophy click, flag turn) | `default_block_use` (block part, server; host `player_trigger_block_use` fires it) | trophy, flag |
| Placement, the player's facing and the stored data | `set_placed_by` (block part, server); `on_block_placed_by` (item part) | flag (colour, angle), trophy (trophy name and cooldown from the stack) |
| Item-side use, colour cycle in the air, no place while sneaking | `use_item` (item part) for the flag cycle; `use_on` (item part) for sneaking | flag |
| Neighbour update, placement check, breaking when unsupported | `neighbor_changed` (block part, server) | flag, sky |
| Redstone signal reading | `level_has_neighbor_signal` (host) | sky |
| Scheduled tick (sky flip) | `tick_block` (block part, server) | sky |
| Tile entity tick (trophy cooldown and tick behaviour) | `block_entity_tick` (block_entity part, server) | trophy |
| Shape by state (flag by orientation, sky active is empty) | block shape by state (`state_for_placement` and shape of the block) | flag, sky |
| Drop on a living entity's death (trophy drop) | `living_drops` (hook server, cancel) and `entity_roll_death_loot` (host, not needed by the rule) | trophy |
| Explosion at a point (creeper trophy) | `level_explode` (host) | trophy |
| Set on fire for a player (blaze trophy) | `entity_set_remaining_fire_ticks` (host, EntitiesBackendMut) | trophy |
| Poison and blindness on a player (cave spider, witch) | `mob_effect_added` (hook, listen) observes; adding: the living host's add-effect (name not checked; simple's `addEffect` note applies) | trophy |
| Give the player an item (trophy drop from click) | `level_spawn_item` (host) for an item entity; the player pickup path is the player host (name not checked) | trophy |
| Sound at the block | `play_level_sound_at_position` (hook, may cancel) observes; playing: the level sound host (name not checked) | trophy |
| Chat line to a player (witch) | `player_hide_messages` (host, for hiding only); sending a line: not checked | trophy |
| Random ticks of a block | none needed | none |

Gaps: none. The sky's see-through is the mod pipeline at `AfterSky` (names.md facts). The skeleton's arrow and the enderman's ender pearl are `summon` with their compound (`Motion`, `Owner`), as names.md says. The trophy mobs are standalone models (`model`), not an entity draw.

## Recipes (port terms)

| Output | Config.java | Inputs |
|---|---|---|
| flag x3 | 422-426 | shaped: `c:rods/wooden` (stick), carpet any colour (`minecraft:carpets`) |
| sky normal x6 | 602-608 | shaped: `c:glass/colorless`, `minecraft:ender_eye`, `minecraft:end_stone` |
| sky inverted, sky normal (flip) | 609-610 | shapeless: normal or inverted sky (metadata 0 and 1) + `minecraft:redstone_torch` |
| donation_station x1 | 561-568 | shaped: `minecraft:porkchop` (8, edge), `c:chests/wooden` (centre) |
| trophy (25) | none | creative only, drops from mobs |

## Settings (Config.java)

| Key (category, name) | Default | Live | Used by |
|---|---|---|---|
| trophy, trophyDropChance | 0.001 (legacy) | yes | trophy drop rule |
| trophy, trophyDropChanceFormula | `let([bias=rand()/4, selection=rand()], (looting + bias) * chance - selection)` (written as Rust, decision 3) | yes | trophy drop rule |
| loot, donationStation (`donationStationLoot`) | false | no | donation_station loot (base's table) |

## For base

Shared files that base owns (the decor data tickets do not edit them):
- Display names: `flag`, `sky` (normal; inverted has its own name key `sky.normal`, the inverted variant's name not checked), `trophy` (the name of the block; the trophy stack's name is `entity.<Trophy>.name` with the 25 trophy names), `donation_station`: the original's own from the jar's `en_US.lang` (not read by this part).
- Creative tab OpenBlocks: `flag` (once; the tab icon is the flag, per base), `sky` (normal and inverted), `trophy` (all 25 trophies), `donation_station`. The trophy has no recipe, so it is in the tab as creative only.
- Trophy is missing from base's registration list (`openblocks.parts/base.md` around line 226 names the flag, sky and donation station of decor but not `trophy`): base must add it to the registration order.
- Tags: the recipes use `c:rods/wooden`, `c:glass/colorless`, `c:chests/wooden` and `minecraft:carpets`, `minecraft:porkchop`, `minecraft:redstone_torch`, `minecraft:ender_eye`, `minecraft:end_stone`. No new tag files.
- `mods/openblocks/asset-map.json`: flag textures `textures/models/flagpole.png`, `textures/models/flag.png`, block icon vanilla `planks_oak`; sky `sky_inactive`; donation station `donationstation` (block side), `textures/models/piggy.png`; trophy: the 25 mob skins (vanilla mob textures; not checked which files), the trophy block's own texture (not set in the Java, not checked); sounds `mob.chicken.plop`, `random.bow`, `random.fizz` (vanilla names) and the vanilla living sound of each mob.
- Event handler: `TrophyHandler` (the `living_drops` handler) is decor's.

## Open questions (answered by the conductor, 2026-12-29)

1. Sky: answered, no engine gap. The active sky is drawn by a mod pipeline that writes depth at `RenderLevelStage::AfterSky` (alpha 0), so the world behind it fails the depth test and the sky shows through. Ticket `decor-sky-draw`.
2. Donation station: answered. The button stays drawn at its place and size; its text says that no address is opened; clicking it does nothing (no address is ever opened).
3. Donation station authors: still open. The mod name and authors come from the item's namespace and the mod's metadata; the port has no mod metadata, so the authors line shows empty. Conductor to accept or decide.
4. Trophy arrow and ender pearl: answered, no gap. Both are spawned with `summon` (the skeleton's arrow with `Motion`, the enderman's pearl with `Owner` and `Motion`), as names.md says. Tickets `decor-trophy-behaviours-creeper-skeleton` and `decor-trophy-behaviours-enderman`.
5. Trophy mob models: answered. `make hook-find` shows no world draw of a living mob (`entity` is GUI-only). Each mob is boxes with the vanilla texture, five mobs per model ticket (`decor-trophy-models-1` to `-5`); the drawing is `decor-trophy-draw`.
6. Trophy creeper explosion: answered. The explosion breaks no blocks: the last argument of 1.7.10's `createExplosion` (`func_72876_a`) is whether blocks are destroyed, and it is false.
7. Donation station loot: answered. The setting `loot/donationStation` and its chest entry are decor's own (ticket `decor-donation_station`).
