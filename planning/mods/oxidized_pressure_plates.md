# Oxidized Pressure Plates: technical specification

Class names without a version are 3.0.0.18's (`assets/decompiled/ObsidiPlates-1.7.10-universal-3.0.0.18`). Registry ids below are `oxidized_pressure_plates:<name>`.

## 1. Overview & Version Target

| Version | Pack | Minecraft | Archive | Decompiled |
|---|---|---|---|---|
| 1.2.0.3 | Direwolf20 | 1.4.7 (built for 1.4.6) | `assets/direwolf20/mods/obsidiplates-universal-1.2.0.3.zip` | `assets/decompiled/obsidiplates-universal-1.2.0.3` (obfuscated names) |
| 3.0.0.18 | Agrarian Skies 2 | 1.7.10 | `assets/agrarian/mods/ObsidiPlates-1.7.10-universal-3.0.0.18.jar` | `assets/decompiled/ObsidiPlates-1.7.10-universal-3.0.0.18` |

- **Author** (`mcmod.info`): Myrathi; credits JadedCat. Mod id `ObsidiPlates`.
- **Licence** (`LICENSE.txt`, README, both versions): Creative Commons BY-NC-ND 3.0 Unported (Q1).
- **What it is**: pressure plates only players press (obsidian) or only mobs press (mossy cobblestone), each also silent, shrouded (nearly invisible), or both.
- **No art**: neither archive has a texture. Every face is a vanilla block texture (2.4); none is to be invented.

### Versions

| Feature | 1.2.0.3 | 3.0.0.18 | Used |
|---|---|---|---|
| Player plate | yes | yes | 3.0.0.18 |
| Mob plate, silent, shrouded, both | no | yes | 3.0.0.18 |
| Hardness, blast resistance (today's units) | 12.5, 1200 | obsidian 12.5, 1200; mossy 2.0, 6 | 3.0.0.18 |
| Crafting | the obsidian plate (same recipe) | 8 recipes | 3.0.0.18 |
| Smelting back | no | 6 recipes | 3.0.0.18 |
| Settings | block id 1555 | `shroudAlpha` | 3.0.0.18 |

Nothing exists only in 1.2.0.3: its one block (class `c`, a subclass of vanilla's plate set to players only) is 3.0.0.18's plain obsidian plate.

## 2. Systems

### 2.1 Variants and metadata
`BlockMultiPressurePlate$EnumPlates#getMeta`, `#typeFromMeta`. One block, 16 metadata values:

| Bit | Meaning |
|---|---|
| 1 | pressed |
| 2 | silent |
| 4 | kind: 0 obsidian (players), 1 mossy (mobs) |
| 8 | shrouded ("hidden") |

In the port each of the 8 variants is a block of its own, with one state property, `powered`. The third enum value, `UNKNOWN`, is never registered or reachable.

### 2.2 Who presses a plate
`BlockMultiPressurePlate#getPlateState`, `#getSensitiveAABB`. Something in the box x and z 0.125 to 0.875, y 0 to 0.25 of the block (vanilla's plate today uses 0.0625 to 0.9375: ours is smaller):
- **Obsidian**: players only (`EntityPlayer`).
- **Mossy**: mobs only (`EntityLiving`: monsters, animals, villagers, golems), never players. The README calls them NPCs.
- **Neither**: dropped items, arrows, boats, minecarts, experience.
- An entity that ignores plates (`doesEntityNotTriggerPressurePlate`, the bat) does not count. Today's spectators do not either.

### 2.3 Pressing, releasing, signal
`BlockMultiPressurePlate#func_149670_a` (an entity is inside), `#func_149674_a` (tick), `#setStateIfMobInteractsWithPlate`.
- **Press**: an entity inside an unpressed plate makes it look (2.2); if found it is pressed at once.
- **Release**: while pressed it looks again every 20 ticks; it stays pressed while someone is there, else releases. The block also takes random ticks, which look again too, so a release can rarely come sooner.
- **Signal** (`#func_149709_b`, `#func_149748_c`): 0 or 15, never between. Pressed: weak 15 on every side, and strong 15 into the block below. Neighbours of the plate and of the block below are updated on each change, and when a pressed plate is removed.
- **Click**: `random.click` at the block's middle, y + 0.1, volume 0.3, pitch 0.6 on press and 0.5 on release. Silent plates make none. Only the click is silenced, not steps, breaking or placing.

### 2.4 Look
`BlockMultiPressurePlate#func_149691_a`, `MultiPressurePlateRenderer#renderWorldBlock`, `#renderInventoryBlock`. Vanilla textures only:

| Variant | Top | Bottom and the 4 sides |
|---|---|---|
| Obsidian, shrouded obsidian | `minecraft:block/obsidian` | `minecraft:block/obsidian` |
| Silent, shrouded silent obsidian | `minecraft:block/obsidian` | `minecraft:block/white_wool` |
| Mossy, shrouded mossy | `minecraft:block/mossy_cobblestone` | `minecraft:block/mossy_cobblestone` |
| Silent, shrouded silent mossy | `minecraft:block/mossy_cobblestone` | `minecraft:block/white_wool` |

- **Shape** (`#setBlockBoundsBasedOnState`), in pixels: `[1, 0, 1, 15, 1, 15]`; pressed, height 0.5. No collision. No facing. Texture coordinates follow the bounds, as on vanilla's plate. Pressed or not, the textures are the same.
- **Shroud**: in the world every face is drawn blended at alpha 0.11 (setting `shroudAlpha`), in the translucent pass. Others are opaque. No ambient occlusion; vanilla's face shading (top 1, bottom 0.5, north and south 0.8, east and west 0.6).
- **Item** (`#func_149683_g`): drawn as a 3D block, `[0, 6, 0, 16, 10, 16]`, with the same textures per face. Shrouded items are at alpha 0.5, a constant that is not the setting.
- The selection outline shows on shrouded plates too.

### 2.5 Settings
`ObsidiPlates#readConfigurationFile`. One: `Settings.shroudAlpha`, default 0.11, "Alpha value for rendering shrouded plates (min=0.11)". A lower value is raised to 0.11. (1.2.0.3: only the block id, 1555.) Nothing else can be turned off.

**The port has no setting**: the alpha is a constant, 0.11 (28 of 255) in the world and 0.5 (128 of 255) for the item, put on the shrouded sprites when the game loads them (Q3). The textures are read from the player's active resource packs, so a pack that changes obsidian, mossy cobblestone or white wool changes the shrouded plates too.

### 2.6 Creative tab
Vanilla's Redstone tab, no tab of its own. Order (`BlockMultiPressurePlate#func_149666_a`), for obsidian then mossy: plain, shrouded, silent, shrouded and silent.

## 3. Blocks

### 3.1 All plates
`BlockMultiPressurePlate`. Common to the 8:
- **Material** stone, stone sounds. Any pickaxe mines it, a wooden one too (the obsidian plate does not need diamond); without a pickaxe it drops nothing.
- **Drops** itself, the same variant, unpressed (`#func_149692_a`).
- **Support** (`#func_149742_c`, `#func_149695_a`): needs a block below with a solid top face, or a fence. The port asks today's rule for plates (a rigid top), which also takes glass; 1.7.10 refused it. Decided: today's rule. When that goes, the plate pops off as an item.
- **Pistons** (`#func_149656_h`): break it, with its drop. Mobs path through it. Water does not wash it away.
- No GUI, no block entity, no use on right-click.

### 3.2 Obsidian plates
`EnumPlates.OBSIDIAN`. Pressed by players only. Hardness 12.5 (a quarter of obsidian's 50), blast resistance 1200, obsidian's own.

### 3.3 Mossy plates
`EnumPlates.MOSSY`. Pressed by mobs only. Hardness 2.0, blast resistance 6, both mossy cobblestone's own.

## 4. Items
`ItemMultiPressurePlate`: the block items only. Stack 64, no durability, no use but placing. No tools, armour or other items.

**Names** (`EnumPlates#registerNames`): vanilla's plate name in 1.7.10, "Pressure Plate", plus "", " (Silent)", " (Shrouded)" or " (Shrouded, Silent)". Obsidian and mossy plates have the same names: the enum's words "Players" and "NPCs" are never used (Q2).

## 5. World generation & resources
None.

## 6. Complete registry

| Id | Name | Original (block `ObsidianPressurePlate`) | Pressed meta |
|---|---|---|---|
| `obsidian_pressure_plate` | Pressure Plate | meta 0 (1.2.0.3: 1555:0) | 1 |
| `shrouded_obsidian_pressure_plate` | Pressure Plate (Shrouded) | meta 8 | 9 |
| `silent_obsidian_pressure_plate` | Pressure Plate (Silent) | meta 2 | 3 |
| `shrouded_silent_obsidian_pressure_plate` | Pressure Plate (Shrouded, Silent) | meta 10 | 11 |
| `mossy_pressure_plate` | Pressure Plate | meta 4 | 5 |
| `shrouded_mossy_pressure_plate` | Pressure Plate (Shrouded) | meta 12 | 13 |
| `silent_mossy_pressure_plate` | Pressure Plate (Silent) | meta 6 | 7 |
| `shrouded_silent_mossy_pressure_plate` | Pressure Plate (Shrouded, Silent) | meta 14 | 15 |

All are [3.0.0.18]; the first is in 1.2.0.3 too. 8 blocks with their block items; no other item, entity, block entity, GUI, packet, key, command, sound or generator.

## 7. Recipes
`ObsidiPlates#modsLoaded`; 1.2.0.3 `e#a(FMLPostInitializationEvent)` (the first row only). Data files, no hook. Every recipe gives 1.

| Result | Shaped recipe |
|---|---|
| `obsidian_pressure_plate` | 2 `minecraft:obsidian` side by side |
| `mossy_pressure_plate` | 2 `minecraft:mossy_cobblestone` side by side |
| `silent_<kind>_pressure_plate` | the plain plate above 1 wool |
| `shrouded_<kind>_pressure_plate` | the plain plate in the middle, `minecraft:quartz` in the 4 corners, `minecraft:glowstone_dust` on the 4 sides |
| `shrouded_silent_<kind>_pressure_plate` | the same around the silent plate |

Wool is any colour (`#minecraft:wool`): the recipe is given the block, which 1.7.10 takes as any damage value, though the README says white. A shrouded plate cannot be made silent.

**Smelting** (furnace, 200 ticks, no experience): each kind's silent, shrouded, and shrouded silent plate back to its plain plate. 6 recipes. No blasting.

14 recipes. No machine recipe types.

## 8. Hazards
None: no explosions, fire or griefing. The original's behaviour is kept (`planning/classic-bug-policy.md`, section 24).

## 9. Hooks needed
`mod_api::Hooks` (Horizon 26.4.1), in `mods/oxidized_pressure_plates/hooks`. Block parts on our own 8 blocks.

| mod_api | Feature |
|---|---|
| `entity_inside` (block part) | press; its host cannot write, so it asks for the change through the event |
| `tick_block` (block part), `schedule_block_tick` | look again every 20 ticks, release |
| `block_signal` | weak and strong 15 while pressed |
| `can_survive` (block part) | solid top or fence below |
| `level_entities_in`, `entity_is_spectator` | who is on the plate |
| `level_play_sound` | the click |

- The engine has no hook over which entities press a vanilla plate (`make hook-find TEXT="pressure plate"` finds none). A `minecraft:stone_pressure_plate` template would probably bring vanilla's own trigger, box and click, so either it is kept from running or another template is used: the step 3 code ticket (`blocks-code`) settles it (Q4).
- The shroud: `register_sprite_sources` and `sprite_source_read` make its six sprites on every resource load (Q3).
- Hardness, resistance, sounds, tool, shape, drops, tags and recipes are data where the block file allows; `piston_push_reaction` (block part) exists if the piston reaction is not.

## 10. Uses from rekkit_core
None, and nothing is missing from it.

## 11. Open questions
- **Q1 Licence** (settled by the user, 2026-12-28: "License for the port is MIT."): the port is our own code with no asset of theirs, under MIT. The original stays BY-NC-ND 3.0; the README credits Myrathi and says so.
- **Q2 Names** (settled): both kinds keep the original's identical names. "Pressure Plate" is 1.7.10's vanilla string, taken from the README, not checked in a 1.7.10 language file.
- **Q3 Shroud alpha** (settled by the user, 2026-12-28: "Make them at load time"; "if a player is using a resource pack, the pressure plates use the texture from it."): `content/assets/minecraft/atlases/blocks.json` lists six entries of the mod's own type `oxidized_pressure_plates:faded`. For each, the mod reads the texture from the active packs and gives its first frame with every pixel's own alpha times 28 of 255 for the block in the world, or 128 of 255 for the item. No Minecraft art is shipped. (An earlier version of this outline said Horizon loads terrain textures only from files. That was wrong: a mod can answer an atlas entry.) No `shroudAlpha` setting. Every other face names `minecraft:block/obsidian`, `minecraft:block/mossy_cobblestone` or `minecraft:block/white_wool` directly; those are not copied.
- **Q4 Template** (settled): `minecraft:moss_carpet` with a `powered` property, our own shapes and no collision. It brings no plate trigger, box or click. `entity_inside` notes the plate, and the end of the server tick looks and changes it.

<!-- parts:begin (make spec-merge writes this; edit the part files) -->
## Part details

### blocks

### One block, 8 plates
`BlockMultiPressurePlate`: one block in the original, 8 in the port, all alike but for three things: who presses them (kind), whether they click (silent), how they are drawn (shrouded, and the wool faces of silent ones). Stone material and sounds, random ticks on, no collision box, shape 14 x 14 pixels, 1 high, 0.5 pressed.

### Press and release
`#func_149670_a` looks only when unpressed, `#func_149674_a` only when pressed; both go through `#setStateIfMobInteractsWithPlate`, which looks in the box (`#getSensitiveAABB`), changes the pressed bit, tells the neighbours of the plate and of the block below, clicks unless silent, and asks for a tick in 20 while someone is there. So a plate releases at the first look after the last one left: up to 20 ticks later.

### Hardness and resistance
`#func_149712_f`, `#getExplosionResistance`: the base block's, hardness times 0.25 (obsidian: 12.5) or 1 (mossy cobblestone: 2.0); resistance 1200 and 6.

### Support and drops
`#func_149742_c`, `#func_149695_a`: solid top or fence below, else it drops itself and goes. `#func_149692_a` clears the pressed bit of the drop. Pistons break it (`#func_149656_h`, 1).

### Faces
`#func_149691_a`: silent plates have white wool on every face but the top; everything else is the base block's texture. All 8 are drawn in the translucent pass (`#func_149701_w`), only shrouded ones with an alpha.

### items

### Plate block items
`ItemMultiPressurePlate`, the only item class: the block item of all 8 plates, no item of its own. Stack 64 (the default, never set), no durability, no use but placing. The damage value picks the variant (`getMetadata` clears the pressed bit, so a plate is always placed unpressed); in the port each variant is its own item.

### Item look
Drawn as a block 4 pixels high (2.4), not as a flat sprite. `func_77617_a` gives the top face's texture as the icon. Shrouded ones use the alpha 128 sprites.

### Item names
`EnumPlates#registerNames`, `#getUnlocalizedNameFromDamage`: "Pressure Plate", "Pressure Plate (Silent)", "Pressure Plate (Shrouded)", "Pressure Plate (Shrouded, Silent)", the same for both kinds (Q2, settled).

### other

### 1.2.0.3, the older version
`e` is the mod class, `c` its one block, `a` (path of a texture folder the archive does not have), `b` (version text) and `d` (log) helpers with nothing a player sees. Registered: 1 block, 1 recipe, 1 setting. All of it is in 3.0.0.18.

- `c`: vanilla's pressure plate class with the obsidian texture and the players-only trigger; hardness 12.5, resistance 2000 (1200 in today's units), stone sounds, vanilla's own name key `pressurePlate`.
- `e#a(FMLPostInitializationEvent)`: 2 obsidian side by side make 1 plate.
- `e#a(File)`: the block id, default 1555. Ids are gone from the game: not ported.

### other2

### Start-up
`ObsidiPlates`: `preInit` reads the settings and makes the block, `load` registers the renderer (`ClientProxy`), `modsLoaded` adds the 14 recipes. No event handler, tick handler, packet, key, command or sound of its own.

### Renderer
`MultiPressurePlateRenderer`: draws the six faces of the block's bounds with vanilla's face shading and no ambient occlusion, at the shroud's alpha when shrouded; faces hidden by a full neighbour are left out. Its grass branch never applies to these textures. In the port: plain block models, and for shrouded plates the sprites made at load time (Q3).

### Not ported
`OPLog` (log), `Version` and `Util` (version text, texture path helpers; the mod has no texture): nothing a player sees. The `shroudAlpha` setting: a constant (2.5).
<!-- parts:end -->
