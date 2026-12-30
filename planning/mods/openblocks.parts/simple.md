# OpenBlocks: group `simple` (part simple)

Six blocks and one item, no screen. Heal has a tile entity that ticks, nothing else. Source: OpenBlocks 1.7.10-1.6 (Agrarian Skies 2 pack). Java paths are under `assets/decompiled/OpenBlocks-1.7.10-1.6/openblocks/`. Registry in `OpenBlocks.java`: ladder 455-456, heal 465-466, sponge 485-486, path 497-498, ropeladder 511-512, scaffolding 539-540, spongeonastick 604-605. Vanilla names: `planning/mods/openblocks.names.md` (the table is the rule; `field_150480_ab` is fire).

### ladder
- Class `BlockLadder` (extends the vanilla trapdoor base `BlockTrapDoor`, field `field_150415_aT`). Registry name `ladder`, creative tab OpenBlocks.
- Material wood (`field_151575_d`). Hardness 3.0. Step sound wood (`field_149766_f`). Not opaque. Normal render (render id 0).
- Shape by metadata (`func_150117_b`, setBlockBoundsBasedOnState): bits 0-1 facing (0 = +z side, 1 = -z, 2 = +x, 3 = -x), bit 4 open, bit 8 on top. Open: a panel 1/8 thick on the facing side. Closed: a plate 1/8 thick at the top (bit 8) or at the bottom. Collision (`func_149668_a`) and selection (`func_149633_g`) both come from that state shape.
- Climbable only while open: `isLadder` is metadata bit 4.
- Right click toggles open and closed as a trapdoor (inherited from `BlockTrapDoor`; vanilla code).
- Static `disableValidation = false` is declared here and not read in this class.
- Recipe (Config.java 382-383): shapeless 1 ladder from `minecraft:ladder` and `minecraft:oak_trapdoor` (shapeless: metadata 0 only).
- Settings: none of its own.

### ropeladder
- Class `BlockRopeLadder` (extends `OpenBlock`). Registry name `ropeladder`, default item block.
- Material circuits (`field_151594_q`). Hardness 0.4. Step sound ladder (`field_149774_o`). Not opaque. Render id `OpenBlocks.renderIdFlat`, drawn by `BlockRopeLadderRenderer`: one double-sided flat quad on the facing side, thickness 1/64 (`RENDER_THICKNESS` 0.015625), texture = the block's side-0 icon. Not a cube.
- Rotation: four directions (`FOUR_DIRECTIONS`); placement on a surface (`SURFACE`); not rotatable with the tool.
- Collision (`func_149668_a`, `func_149743_a`): a slab 1/16 thick (`COLLISION_THICKNESS` 0.0625) on the facing plane. A living entity collides with it only when its horizontal facing (`BlockUtils.get2dOrientation`) equals the rope's facing north; otherwise it passes through. A non-living entity always collides.
- Selection box (`func_149633_g`): 1/64 thick.
- Climbable from every side: `isLadder` is always true.
- Drop (`func_149745_a`): 1 item, or 0 when `Config.infiniteLadder` is on.
- Placement (`afterBlockPlaced`): after the placed block, it places more ropeladders downward (y-1, y-2 ...) while the cell is air and the manipulator places it. Each one takes one item from the stack unless infinite mode is on. The loop ends at y <= 0 (world bottom 0 in the original), at a non-air cell, or when the stack would drop to 1 (non-infinite).
- Neighbour update (`func_149695_a`, `onNeighborBlockChange`): breaks itself when the cell in front (facing direction) is air and the block above is not this block.
- Break (`func_149749_a`, `breakBlock`): breaks the rope below (y-1) when it is also this block, dropping its item, then removes it: a chain break down the rope. Depth = rope length.
- Recipe (Config.java 555-559): shaped, 8 ropeladders from `sts / sts / sts`, `t` = `c:rods/wooden`, `s` = `minecraft:string`.
- Settings: `Config.infiniteLadder` (category `ladder`, key `infiniteMode`, default false, on-line modifiable). Off: a placed item is used per rope block. On: the placement chain costs nothing and breaking drops nothing.

### path
- Class `BlockPath` (extends `OpenBlock`). Registry name `path`, default item block.
- Material ground (`field_151578_c`). Hardness and sound: not set here (`OpenBlock` default: hardness 1.0, step sound stone). Not opaque.
- Collision (`func_149668_a`) returns null: no collision, entities walk through. Selection box: 0..0.1 tall (constructor `func_149676_a`).
- Placement (`func_149742_c` with `isValidLocation`): only where the block below is side-solid on the UP face.
- Neighbour update (`func_149695_a`): on the server, if the block below is no longer valid, drop the block as an item (`func_149697_b`) and remove it (`func_147468_f`).
- Drawing (`BlockPathRenderer`): for each block position it seeds a random generator from x, y, z (`(x ^ 31) * (y ^ 11) * z ^ i * 113`, i = 0..9) and draws up to 10 non-overlapping sub-boxes: width and length 0.1-0.4, a top at 0.02-0.07 above the floor, each with the block's texture; the inventory item is the same drawing, moved to the centre. The engine gives no per-position procedural model, so the port bakes it: see the plan below.
  - Plan: bake a small set of model variants (for example 16), each the 10-box pattern of one seed; a block's variant is picked by a hash of its x, y, z. Each variant is a model with its boxes as elements, and the inventory item uses variant 0. The contract checks that the variant is chosen from the position and that a variant with a plain cube or a single box fails.
- Recipe (Config.java 504-506): shapeless 2 paths from `c:stones` and `c:cobblestones` (ore keys `stone`, `cobblestone`).
- Settings: none.

### scaffolding
- Class `BlockScaffolding` (extends `OpenBlock`). Registry name `scaffolding`.
- Material cloth (`field_151580_n`). Hardness 0.1. Step sound: not set here (stone default). Not opaque. Random tick enabled (`func_149675_a(true)`).
- Tick (`func_149674_a`, updateTick: runs for random ticks and for scheduled ticks): if `Config.scaffoldingDespawnRate <= 0` or `random.nextInt(rate) == 0`, the block drops one item (`func_149697_b`, meta 0, fortune 0) and is removed (`func_147468_f`). Default rate 4: one random tick in four removes it. Rate 0: it breaks on the first tick.
- Sides: a face is not drawn against another scaffolding (`func_149646_a`, client only).
- Not climbable (no `isLadder`). The vanilla scaffolding climbs; this one does not.
- Fuel (Config.java 638-646): `GameRegistry.registerFuelHandler` gives the scaffolding item a burn time of 100 ticks. Port: the item's cooking-fuel burn time (engine `item_burn_time` host read).
- Recipe (Config.java 638-640): shaped, 8 scaffolding from `sss / s s / sss`, `s` = `c:rods/wooden`.
- Settings: `Config.scaffoldingDespawnRate` (category `scaffolding`, key `despawnRate`, default 4, on-line modifiable).

### sponge
- Class `BlockSponge` (extends `OpenBlock`). Registry name `sponge`.
- Material sponge (`field_151583_m`). Step sound cloth (`field_149775_l`). Full cube. Harvest: axe, level 1 (`setHarvestLevel`).
- Clearing (`clearupLiquid`, server only): every liquid block (material liquid, `func_76224_d`) in the cube of `Config.spongeRange` around the sponge (default 3: 7 x 7 x 7) is set to air. If lava was among them, it queues a block event (`func_147452_c`, id 0, param 0).
- Scheduling: placement (`afterBlockPlaced`) clears and schedules the next tick 100 + random(0..4) ticks later (`func_147464_a`). The scheduled tick (`func_149674_a`) clears and reschedules the same way. The block also ticks at random (`func_149675_a(true)`), and the random tick runs the same `func_149674_a`, so it clears and reschedules too.
- Neighbour update (`func_149695_a`): clears the liquid only. It schedules nothing.
- Block event (`func_149696_a`): client spawns 20 `largesmoke` particles at the sponge (`func_72869_a`); server sets the block to fire (`field_150480_ab`, `fire`) with flags 3 (`func_147465_d`). The sponge is replaced by fire, it does not dry.
- Recipe (Config.java 465-467): shapeless 1 sponge from `minecraft:white_wool` (shapeless: metadata 0 only, white) and `c:slime_balls`.
- Settings: `Config.spongeRange` (category `sponge`, key `spongeRange`, default 3, on-line modifiable).
- Anti-crash (classic-bug policy rule 2): the clearing is capped at the 7^3 cube per run; a neighbour update schedules nothing, so no chain of sponges can keep one another going. The port keeps that.

### spongeonastick
- Class `ItemSpongeOnAStick` (extends `Item`). Registry name `spongeonastick`, creative tab OpenBlocks, stack size 1 (`func_77625_d(1)`).
- Durability (constructor, `func_77656_e`): `Config.spongeMaxDamage` (default 256, key `spongeStickUseCount`).
- Use on a block (`func_77648_a`, onItemUse): soaks up the cube of radius `Config.spongeStickRange` (default 3) around the clicked block. Use in the air (`func_77659_a`, onItemRightClick): soaks up the same cube around the player's block position. Both return true and do nothing on the client.
- Soak (`soakUp`, server only): each liquid block in the cube is set to air (`func_147468_f`) and counts as one damage. When damage reaches the maximum (`func_77612_l`), the stack count is set to 0 (destroyed). Lava among the removed blocks destroys the stack and sets the player on fire for 6 seconds (`func_70015_d(6)`; that name is not in the names table, its meaning is "set on fire").
- Quirk kept (classic): the cap check `break` leaves only the innermost loop, so the scan goes on in the next cells and can take more than the maximum before the stack is destroyed. The scan is bounded (7^3 cells per use), so it cannot freeze the game.
- Recipe (Config.java 808-812): shaped, 1 spongeonastick from ` s / w / w`: `s` = `openblocks:sponge` (the block above, any metadata), `w` = `c:rods/wooden`.
- Settings: `Config.spongeMaxDamage` (key `spongeStickUseCount`), `Config.spongeStickRange` (own key `spongeStickRange`, decision 5 of the groups file; the original shares `spongeRange`).

### heal
- Class `BlockHeal` (extends `OpenBlock`), tile entity `TileEntityHealBlock` (extends `OpenTileEntity`). Registry name `heal`, default item block, creative only.
- Material rock (`field_151576_e`). Hardness and sound: not set (`OpenBlock` default). `canBeReplacedByLeaves` false, `isFlammable` false.
- No recipe in Config.java.
- Tile entity tick (`func_145845_h`, updateEntity, every tick, server only): the box is the block's own cell extended up one block: x to x+1, y to y+2, z to z+1 (a 1 x 2 x 1 column that starts at the block). Every player whose box overlaps it is checked. Every 20 world ticks (`getTicks % 20 == 0`), each such player who is not in creative (`field_71075_bZ.field_75098_d` false) gets potion `field_76428_l` (regeneration, id 10) for 1 tick at amplifier 10, and potion id 23 (saturation) for 1 tick at amplifier 0.
- Settings: none.

## Hooks and host calls (`make hook-find`)

| Need | Hook or host call | Blocks |
|---|---|---|
| Climbable | `is_ladder` (block part) | ladder (while open), ropeladder (always) |
| Neighbour update | `neighbor_changed` (block part, server) | path, ropeladder, sponge |
| Placement | `set_placed_by` (block part); `on_place` (block part, server) | ropeladder chain, sponge |
| Scheduled tick | `tick_block` (block part, server) | sponge, scaffolding |
| Random tick | `random_tick` (block part, server) | scaffolding, sponge |
| Block shape | `state_for_placement` (block part); shapes by state through the block | ladder, ropeladder, path |
| Collision for a living entity | `level_collision_boxes` (host, empty context) | ropeladder |
| Block event | `level_block_event` (host) | sponge |
| Block entity tick | `block_entity_tick` and `block_entity_ticks` (block_entity part, server) | heal |
| Use on a block | `use_on` (item part) | spongeonastick |
| Use in the air | `use_item` (item part) | spongeonastick |
| Fuel burn time | `item_burn_time` (host read) | scaffolding |
| Potion on a player | `living_potion_affected` (host read); adding it: the living host's `addEffect` (name not checked) | heal |

Path's drawing: no engine hook; the port bakes variants (see path).

## Recipes (port terms)

| Output | Config.java | Inputs |
|---|---|---|
| ladder x1 | 382-383 | shapeless: `minecraft:ladder`, `minecraft:oak_trapdoor` (metadata 0) |
| ropeladder x8 | 555-559 | shaped: `c:rods/wooden`, `minecraft:string` |
| path x2 | 504-506 | shapeless: `c:stones`, `c:cobblestones` |
| scaffolding x8 | 638-640 | shaped: `c:rods/wooden` |
| sponge x1 | 465-467 | shapeless: `minecraft:white_wool` (white only), `c:slime_balls` |
| spongeonastick x1 | 808-812 | shaped: `openblocks:sponge` (any metadata), `c:rods/wooden` |
| heal | none | creative only |

## Hazards

- Vanilla names: `ladder`, `scaffolding`, `sponge` are vanilla 26.4.1 ids for different blocks (`not_vanilla` in the features file).
- Ropeladder placement and break chains are unbounded in the original (only y). The port keeps that: both stop one cell above the world's lowest cell, with no other bound (decision 9).
- Sponge: clearing is capped at 7^3 per run; no neighbour-triggered chain (see sponge).
- The spongeonastick innermost-loop cap is a quirk kept.
- Infinite ladder mode: no item use; a classic feature, not a dupe.
- Scaffolding decay drops one item for one block: not a dupe.

## Settings (Config.java)

| Key (category, name) | Default | Live | Used by |
|---|---|---|---|
| sponge, spongeRange | 3 | yes | sponge |
| sponge, spongeStickRange (own key; the original shares `spongeRange`) | 3 | no | spongeonastick |
| sponge, spongeStickUseCount (`spongeMaxDamage`) | 256 | no | spongeonastick |
| scaffolding, despawnRate | 4 | yes | scaffolding |
| ladder, infiniteMode (`infiniteLadder`) | false | yes | ropeladder |

## For base

Shared files that base owns (the data tickets do not edit them):
- `en_us.json` display names: ladder "Jaded Ladder", ropeladder, path, scaffolding, sponge, heal, spongeonastick (display names of ropeladder and heal are not in the Java; base chooses them and records the choice).
- Creative tab OpenBlocks: all seven entries, except that heal is creative-only (it has no recipe).
- Tool tags under `data/minecraft/tags`: sponge breaks with an axe (harvest level 1); the other blocks have no harvest tool in the Java. Climbable: the port's climb is the `is_ladder` hook, so no climbable tag is needed for these.
- `mods/openblocks/asset-map.json`: the textures of the jar for each block (ladder, ropeladder, path, scaffolding, sponge, heal, spongeonastick item texture), the step sounds (wood, ladder, cloth; stone is the default), and the textures the path variants use.

## Open questions

1. Path variant count: 16 is a guess to be checked by the contract's look; the original has no fixed count.
2. Display names of ropeladder and heal: base chooses.
