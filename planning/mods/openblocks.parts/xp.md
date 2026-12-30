# OpenBlocks part xp: the fluid, its bucket, the tank, the XP drain, the XP shower and the orb that does not fly

Group `xp` of planning/mods/openblocks.groups.md. Java read: `openblocks/common/LiquidXpUtils.java`, `common/block/BlockTank.java`, `common/block/BlockXPDrain.java`, `common/block/BlockXPShower.java`, `common/tileentity/TileEntityTank.java`, `common/tileentity/TileEntityXPDrain.java`, `common/tileentity/TileEntityXPShower.java`, `common/item/ItemTankBlock.java`, `common/item/ItemFilledBucket.java`, `common/item/MetasBucket.java`, `common/entity/EntityXPOrbNoFly.java`, the tank renderers (`BlockTankRenderer`, `TileEntityTankRenderer`, `TankRenderLogic` inner `TankRenderFluidData`, `TileEntityXPShowerRenderer`, `ModelXPShower`), `OpenBlocks.java` (registrations) and `Config.java` (recipes, settings). Library: OpenModsLib `GenericTank`, `EnchantmentUtils`, `ItemUtils`, `BucketFillHandler`. Vanilla names from planning/mods/openblocks.names.md.

Experience note: the original counts a level with its own 1.7.10 formula (`EnchantmentUtils.getExperienceForLevel`: level x 17 up to 15, then 1.5L^2 - 29.5L + 360 up to 30, then 3.5L^2 - 151.5L + 2220). The port uses today's points per level (the same points the game's own level bar uses). So the XP a tank gives per level differs from the original; the mB-per-point rate (20) does not change.

## Overview of the fluid

### xpJuice (fluid, feature `xpjuice`)
- Java: `OpenBlocks.Fluids.xpJuice` = `new Fluid("xpjuice")`, luminosity 10, density 800, viscosity 1500, unlocalized `OpenBlocks.xpjuice`; registered in preInit (`FluidRegistry.registerFluid`). No world block is declared: a tank-only fluid (`declare_fluid`), never flows in the world.
- Textures: `openblocks:xpjuicestill` and `openblocks:xpjuiceflowing` (ClientProxy sets them on the fluid). Fluid colour: not set in Java, so the fluid is drawn uncoloured (Forge default white).
- Holders: tanks, the XP drain, the XP shower buffer, the vacuum hopper, the XP bottler, the auto anvil and auto enchanting table (machines group), the sprinkler (second fluid).

### LiquidXpUtils (feature `liquid_xp_conversion`)
- `Config.xpToLiquidRatio` = 20: 20 mB per experience point ("features" category, key `xpToLiquidRatio`).
- `liquidToXpRatio(mB)` = mB / 20 (integer division, rounds down).
- `xpToLiquidRatio(xp)` = xp x 20.
- `getLiquidForLevel(level)` = xpToLiquidRatio(getExperienceForLevel(level)) (used by the machines for their tank sizes).
- `XP_PER_BOTTLE` = 8 (a constant; used by the XP bottler, machines group).
- Every conversion rounds down: XP is never created by a round trip (fluid to XP to fluid returns at most what went in).

## Systems

- **xpJuice** — the fluid: properties above, textures, tank-only fluid. Class `common/OpenBlocks.java` `Fluids`.
- **LiquidXpUtils** — the 20 mB per point conversion and the level sizes. Class `common/LiquidXpUtils`.
- **filledbucket (XP bucket)** — item, class `common/item/ItemFilledBucket` with meta `MetasBucket.xpbucket`.
- **tank** — block, class `common/block/BlockTank`, block entity `common/tileentity/TileEntityTank`, renderer `client/renderer/block/BlockTankRenderer` and `client/renderer/tileentity/TileEntityTankRenderer` (with `tileentity/tank/TankRenderLogic`).
- **tank_item** — the tank's block item, class `common/item/ItemTankBlock` (keeps its fluid).
- **xpdrain** — block, class `common/block/BlockXPDrain`, block entity `common/tileentity/TileEntityXPDrain`.
- **xpshower** — block, class `common/block/BlockXPShower`, block entity `common/tileentity/TileEntityXPShower`, model `client/model/ModelXPShower`, renderer `client/renderer/tileentity/TileEntityXPShowerRenderer`.
- **xp_orb_no_fly** — entity, class `common/entity/EntityXPOrbNoFly` (extends the vanilla XP orb), registered as `XPOrbNoFly` id 709.

## Complete registry (this part)

| Kind | Id | Registration (OpenBlocks.java) |
|---|---|---|
| block | `tank` | `@RegisterBlock(name="tank", tileEntity=TileEntityTank, itemBlock=ItemTankBlock)` line 473 |
| block | `xpdrain` | `@RegisterBlock(name="xpdrain", tileEntity=TileEntityXPDrain)` line 503 (field `xpDrain`) |
| block | `xpshower` | `@RegisterBlock(name="xpshower", tileEntity=TileEntityXPShower)` line 535 (field `xpShower`) |
| item | `filledbucket` | `@RegisterItem(name="filledbucket", textureName="[none]")` line 576; meta 0 = `xpbucket` |
| fluid | `xpjuice` | `OpenBlocks.Fluids.xpJuice`, line 550 |
| entity | `xp_orb_no_fly` | `EntityRegistry.registerModEntity(EntityXPOrbNoFly, "XPOrbNoFly", 709, ..., 64, 1, true)` line 342 (tracking range 64 blocks, update every tick, velocity sent) |

Config options read by this part (category, key, default):
- `tanks` `bucketsPerTank` = 16 (tank capacity = 1000 x 16 = 16000 mB).
- `tanks` `tanksEmitLight` = true (a tank holding fluid emits its fluid's luminosity).
- `tanks` `displayAllFilledTanks` = true (creative tab lists a filled tank per registered fluid).
- `tanks` `shouldTanksUpdate` = true (master switch for tank balancing and draining down).
- `tanks` `tankFluidUpdateThreshold` = 0 (balance only when the suggested level differs by at least this many mB).
- `features` `xpToLiquidRatio` = 20 (mB per XP point).

## Recipes (Config.java)

- tank: shaped, output 2: `"ogo"`, `"ggg"`, `"ogo"`; `g` = `c:glass_panes` (`paneGlass`), `o` = `minecraft:obsidian` (`field_150343_Z`). Config line 428-432.
- xpshower: shaped, output 1: `"iii"`, `"  o"`; `i` = `c:ingots/iron` (`ingotIron`), `o` = `minecraft:obsidian`. Config line 634-636.
- xpdrain: shaped, output 1: `"iii"`, `"iii"`, `"iii"`; `i` = `minecraft:iron_bars` (`field_150411_aY`, the 1.7.10 name in planning/mods/openblocks.names.md). Config line 524-526. Nine iron bars for one drain, as written in the Java.
- filledbucket (xpbucket): no crafting recipe. Config line 828-831 registers it with the container registry: an empty `minecraft:bucket` (`field_151133_ar`) plus 1000 mB xpJuice is the filled bucket. Its only source is a tank (see below).
- xpjuice: no recipe; no other source.

## For base

- Display names (en_us): Tank, Tank (filled: "%s Tank" with the fluid name, from `ItemTankBlock.func_77653_i` key `<unlocalized>.filled.name`), XP Drain, XP Shower, Bucket of Liquid XP (the bucket's display name is not in Java here; `MetaGeneric("xpbucket")`'s name is set by the lang file), XP Juice (fluid name `fluid_type.openblocks.xpjuice`), XP Orb (no fly).
- Creative tab: tank, xpdrain, xpshower in the block list; filledbucket and the tank's filled variants (one per registered tank fluid, `displayAllFilledTanks`).
- Textures and sounds (`asset-map.json`): `openblocks:xpjuicestill`, `openblocks:xpjuiceflowing`, `openblocks:tank` (the frame sprite, the tank block's icon; the registry name is the default texture name), `openblocks:xpshower` model texture `textures/models/xpshower.png` (32x32), the xpdrain block texture (default, the registry name), the bucket sprite (`MetaGeneric("xpbucket")`, the texture name is set by the meta item, not in these files; the sprite is for base to map), sounds `random.orb` (XP drain, vanilla), `random.fizz` (orb in lava, vanilla).
- Tags: `c:glass_panes`, `c:ingots/iron`, `minecraft:obsidian`, `minecraft:iron_bars` (recipe matches only). `minecraft:bucket` is vanilla.

## Tank (block `tank`)

Shape and rendering:
- `BlockTank`: material rock (field_151576_e), not opaque (`func_149662_c` false), `isSideSolid` true on all sides, not flammable, not replaceable by leaves, `RenderMode.BOTH` (block model plus TESR). Bounds: the default full cube.
- Frame: `BlockTankRenderer.render` draws a thin frame (0.01 overhang) along each of the 12 cube edges with the block's icon (one sprite for every edge). An edge is drawn only when the neighbours on both sides agree: `shouldRenderEdgeT`/`B` compare the direct neighbours and the diagonal one. So joined tanks show no frame between them.
- Fluid: `TileEntityTankRenderer.renderFluid` draws a still fluid cube whose top is four corner heights plus a centre height. Walls on a side are drawn only where that side has no connected tank. Centre height = fill ratio (amount / capacity) plus a wave (`TankRenderUtils.calculateWaveAmplitude` per tank phase), clamped to 0..1. Corner heights come from the diagonal connection (`DiagonalConnection.getRenderHeight`) when one exists, else the centre height. The fluid sprite is the fluid's still icon, tinted by the fluid colour.
- Light: `getLightValue` = the fluid's luminosity (xpJuice 10) when `tanksEmitLight`, else 0; empty tank 0.
- Comparator: `func_149740_M` (has comparator input) true; `func_149736_g` returns 0 when empty, else max(1, trunc(15 x fill ratio)). Java has no null check on the tile here (a tank without its block entity would throw): the port guards it.
- Pick block (middle click) and harvest: a filled tank gives an item whose NBT `tank` holds the fluid (`getItemNBT`); an empty tank gives a plain tank item. `suppressNormalHarvestDrops` true, so the drop is always the one item. The middle-click item of a tank that holds anything is a FULL one (`Amount` = the capacity, `BlockTank.getPickBlock`); only creative players can pick, so the port keeps it.
- Placement: `onBlockPlacedBy` reads the item's NBT `tank` back into the block entity (a placed filled tank keeps its fluid).
- Creative subtypes: `getSubBlocks` lists the plain tank, and when `displayAllFilledTanks` one filled tank per registered fluid (`createFilledTank` makes a full 16000 mB tank of it).

Block entity (`TileEntityTank`, a `SyncedTileEntity`):
- Capacity: `getTankCapacity()` = 1000 x `bucketsPerTank` = 16000 mB. Holds one fluid (`accepts`: empty, or the same fluid).
- Sides: `fill(from, ...)` and `drain(from, ...)` ignore the side. Every face takes and gives fluid.
- Fill (`fill` -> `fillColumn`): fills this tank with what it accepts, then passes the rest to the tank directly above (`y+1`), recursively up to the top of the world (height 255 in the Java). Refuses other fluids.
- Drain (`drain` -> `drainFromColumn`): takes from the tank above first (recursively), then from this tank. So the top of a column empties first.
- Balance (`tryBalanceNeighbors`, server tick): looks at the four horizontal neighbours (N, S, E, W) that accept the fluid. The suggested level is the total of this tank and those neighbours divided by (count + 1). When this tank's amount differs from it by at least `tankFluidUpdateThreshold` (0 by default), each neighbour is set to the suggested amount, and this tank keeps the rest. A neighbour is skipped when it differs by at most 1 mB.
- Fall (`tryFillBottomTank`, server tick): pushes fluid into the tank directly below (`y-1`) when that is a tank: `internalFill` then `internalDrain`. Fluid sinks first, then balances sideways.
- Tick rhythm: a tank marked `forceUpdate` (a neighbour changed, contents changed) runs the fall and balance on the next tick, but only if `shouldTanksUpdate`. It syncs to the client at most every 8 ticks (the sync counter starts at `hashCode % 8`), and sends a block update to neighbours at most every 20 ticks (the update counter starts at `hashCode % 20`). This staggers the load across tanks.
- Hand, empty: right-click drains XP. `tryDrainXp` (only when the tank holds xpJuice): the player's XP to the next level is `getExperienceForLevel(level+1) - current XP` (in points of today's formula for the port). The tank drains up to that many points x 20 mB, gives the player `liquidToXpRatio(drained)` points (rounded down), then drains exactly those points x 20. A player gets at most the points up to their next level in one click, and nothing below 20 mB. Server only (the client returns false).
- Hand, held item: `tryEmptyItem`: if the held item is a fluid container (`FluidContainerRegistry.getFluidForFilledItem`, the xp bucket for xpJuice), the tank is filled with its fluid (`fill(direction, ...)`). The item is used up unless the player is in creative (`ItemUtils.consumeItem` returns the container item when the stack held one only, so the empty bucket comes back). The click counts as handled even when the tank is full. A held item that is not a container does nothing (no XP drain).
- Bucket from the tank: an empty bucket used on the tank fills it with xpJuice (OpenModsLib `BucketFillHandler`, the class `TileEntityTank` is whitelisted by `addToWhitelist`). It takes exactly 1000 mB, only when the tank holds at least 1000 mB of the fluid. This is the only way to get a filled xp bucket.
- Persistence: the fluid (amount and fluid) is in the block entity's NBT (`writeToNBT`/`readFromNBT`, through the tank).

Items (`ItemTankBlock`, item of the tank):
- Stored fluid: NBT key `tank` (a `FluidTank` NBT, capacity 16000). A plain tank has no `tank` tag. `saveTank` removes the tag when empty.
- Name: when it holds fluid, `<unlocalized>.filled.name` with the fluid's name (the rarity colour prefix of the fluid name; an unnamed fluid shows an obfuscated placeholder, a Java quirk: the port shows the fluid name only).
- Tooltip: "`<amount> mB (<percent>%)`", percent = max(100 / capacity x amount, 1), shown only when the tank holds fluid.
- Fill and drain as an item (`IFluidContainerItem`): with a stack of n tanks each tank holds 1/n of the amount; `fill` gives each tank `amount / n` (rounded down) and returns the amount x n actually stored; `drain` takes `maxDrain / n` from each and reports the amount x n. So a stack of n tanks loses at most n-1 mB per call to rounding and never creates fluid.
- Creative: the filled variants come from `displayAllFilledTanks` (the port lists the registered tank fluids, xpJuice among them).
- Stack size: not set in Java; `ItemOpenBlock` does not change it, so the Item default of 64 applies. Tanks with different fluids do not stack.

Scenario material (for the contract, not a spec): tank placed by `/setblock` gives a full cube, not opaque; a tank filled from a bucket reads back 16000 mB total; a tank above a tank drains first; the comparator reads 1 for a near-empty tank and 15 for a full one.

## XP drain (block `xpdrain`)

Shape and facing:
- `BlockXPDrain`: material glass (field_151592_s), not opaque, bounds `(0,0,0)-(1,0.0625,1)`: a plate one sixteenth tall at the bottom of its cell, `FOUR_DIRECTIONS` rotation (the facing is a horizontal direction; the plate is the same in every direction). No custom renderer in the Java; the block uses the default block rendering (model and texture are the registry name's, not checked further).

Block entity (`TileEntityXPDrain`, `OpenTileEntity`, no GUI, no energy):
- Target search (`searchForTank`): every 100 ticks (ticks % 100 == 0, both sides), scans down from `y-1` to `y=1`. The first non-air block that is a fluid handler (a tank or any `IFluidHandler`) becomes the target. The scan stops at the first opaque block (`isOpaqueCube` true) without a handler. A non-air block with no tile entity also counts as a target and then fails the handler check on the next tick (no effect). The target is held as a weak reference; a removed or non-handler target is dropped on the next tick.
- Orbs (server only, each tick, target present): every XP orb whose box lies in the drain's bottom 0.3 block of its cell (x..x+1, y..y+0.3, z..z+1) is offered to the target: `tryConsumeOrb` fills `liquid(orb value)` (20 x value) only when the whole amount is accepted (a partial fill is refused, the orb stays); then the orb is removed.
- Players (server only, each tick): every player whose box lies in the drain's cell (x..x+1, y..y+1, z..z+1) gives up to 4 points per tick: `min(4, player XP)`. The fluid accepted decides how many points leave the player (`liquidToXpRatio` of what the target accepted, then the points are taken from the player). A "random.orb" sound plays every 4 ticks (client-side pitch random).
- Nothing is stored in the drain. Its own NBT is empty.
- Dupe check: points taken from a player equal what the tank accepted, rounded down; the orb is removed only after the fill succeeds. No XP or fluid is created.

## XP shower (block `xpshower`)

Shape and facing:
- `BlockXPShower`: material rock (field_151576_e), not opaque, `FOUR_DIRECTIONS` rotation, `SURFACE` placement mode (OpenModsLib), `TESR_ONLY` render mode (no block model: the shower is drawn by its TESR only).
- Collision and selection box: `(0.4375, 0.4375, 0.0)-(0.5625, 0.5625, 0.5625)` in the block's own frame, rotated by its orientation (`BlockSpaceTransform`): a 2x2 pixel pipe (pixels 7 to 9 on the two axes) reaching 9 pixels out from the wall at its back (the rest of the cell is empty). In pixels for the default orientation: `[7, 7, 0, 9, 9, 9]`, rotated for the placed facing.
- TESR: `ModelXPShower` draws two boxes, `main` (2 x 1 x 9 pixels at y 7, the pipe) and `end` (2 x 1 x 2 at y 7, the nozzle), on a 32x32 texture `textures/models/xpshower.png`. Both boxes are drawn with the orientation rotation.

Block entity (`TileEntityXPShower`, `SyncedTileEntity`, no GUI, no energy):
- Buffer: `GenericTank(1000, xpJuice)` (1000 mB, accepts only xpJuice).
- Power: `isOn` = not powered by redstone (`isBlockIndirectlyGettingPowered`). Recomputed on placement (`onAdded`) and on every neighbour change. Any redstone signal turns it off.
- Each server tick, when on and `ticks % 3 == 0`: `fillFromSide` on the buffer from the block behind it (its `north()` side in its own frame, the wall). OpenModsLib `fillFromSide(50, ...)` drains from that side's fluid handler and fills the buffer; `Math.max(50, space)` makes the 50 a floor, so the shower pulls up to the buffer's whole free space (up to 1000 mB) each cycle. The port keeps the Java's behaviour (see Open questions).
- Then: `xp = floor(buffer / 20)`, `drainable = xp x 20`, buffer drains `drainable`. Orbs are spawned in a loop: each step takes `EntityXPOrb.func_70527_a(xp)` (vanilla's orb split, the orb sizes of the vanilla award; the step is always at least 1) off `xp` and spawns an `EntityXPOrbNoFly` of that value at (x + 0.5, y, z + 0.5), the shower block's own cell at its bottom. Every orb of a cycle appears at once. Up to 50 XP can leave in one 3-tick cycle when the buffer is full (1000 mB / 20).
- `particleSpawnerActive` is set when any orb spawned this tick; the server syncs the shower to clients every tick (`sync()`, not throttled).
- Client: while `particleSpawnerActive` the client spawns a liquid spray (`spawnLiquidSpray` with xpJuice, 0.4 and 0.7 spread) every tick for 10 ticks after the last spawn (timer 10 down to 0), at the level set by the particle option (0 = all, 1 = one in three). The particle count drops with the particle setting.
- Persistence: the buffer is in the block entity's NBT (`readFromNBT`/`writeToNBT` through the buffer tank).

## XP orb that does not fly (entity `xp_orb_no_fly`)

- Class `EntityXPOrbNoFly extends EntityXPOrb`: the same orb value, bounds and pickup as the vanilla orb (a player touching it takes its value, the orb's pickup delay counts down first). Constructors: `(world)` and `(world, x, y, z, xp)`.
- Its tick (`func_70071_h_`) is the vanilla physics without the player search: it runs the base entity update (`super.func_70030_z`, fire and water handling), then `vy -= 0.03`; in lava (Material lava, field_151587_i) it rises at vy 0.2 with random sideways speed and a "random.fizz" sound; it moves and collides; air drag 0.98 per tick, ground drag `blockUnder.slipperiness x 0.98` on the horizontal axes, vy x 0.98; on the ground vy x -0.9, which does nothing, as the collision has just set vy to 0: it does not bounce. It never sets a follow target, so it does not fly to players.
- Age: the orb's age counter increases each tick; it despawns at 6000 ticks (`func_70106_y`).
- Ported: its own declared entity type with its own tick (`hooks/src/xp/xp_orb_no_fly.rs`, spawned by `spawn(host, level, at, value)`), so nothing of the vanilla orb is changed.
- Tracking: 64 blocks, updates every tick, velocity sent (registration line 342).

## Hazards

- `TileEntityXPShower.trySpawnXpOrbs`: the `while (xp > 0)` loop subtracts the split value each step; a split of 0 would spin forever. The port guards it: every step takes at least 1 point and the loop is bounded by the xp in the cycle.
- `BlockTank.func_149736_g` (comparator) dereferences the tile with no null check: a tank without its block entity throws. The port returns 0.
- `TileEntityTank.drainFromColumn` and `fillColumn` recurse up the column (up to 255 frames); the port walks the column iteratively with the world height as the bound.
- `XPShower` syncs every tick. Not a crash; a traffic cost the port keeps per the original unless the sync counter is needed.
- Tank balancing is per tick for every tank with `forceUpdate`; the port keeps the stagger counters (`hashCode % 8`, `% 20`) so tanks do not all sync on the same tick.
- Duplicates: none found. Every conversion rounds down; fluid and XP are removed only after the other side accepted them.

## Hooks (API levels)

- Fluid: `declare_fluid` (registrar, tank-only fluid, for xpjuice), `fluid_key` (host, resolve the id), `fluid_bucket` (host, the declared bucket for a tank-only fluid), `bucket_fluid` (host), `register_fluid_models` (client collect, the still and flowing looks), `fluid_name` (host, the lang name), `fluid_tooltip` (client listen, recipe-viewer wells).
- Tank: `block_entity_submit` and `fluid_box` (`BlockEntityDrawContext`, the fluid cube with its walls and corner heights), `terrain_model` (the frame sprite), `block_entity_tick` (server tick), `block_entity_on_load`, `fluid_tank_insert` and `fluid_tank_extract` (host, neighbour fills and drains by side), `fluid_tank_count` and `fluid_tank_capacity` (host), `light_emission` (`dynamic_light: true`, the fluid's luminosity), `analog_output` and `has_analog_output` (comparator), `right_click_block` (cancel, the held container and the XP drain), `on_block_placed_by` (item part, the stored fluid), `block_drops` (cancel, the one tank item), `level_block_drops` (host), `fill_bucket` and `bucket_empty` (server cancel, the bucket from the tank and the bucket into the tank), `contained_fluid` (client listen, the bucket and tank item's fluid), `empty_contents` (replace, a filled bucket emptied into a tank), `item_tooltip` and `tooltip` (client, the tank's fill line), `item_to_snbt` and `item_from_snbt` (host, the NBT for the tank item).
- XP drain: `block_entity_tick`, `experience_orbs` (host, the orbs in the cell), `pickup_xp` (server cancel), `player_give_experience_points` and `player_set_experience_points` (host, the player's XP points), `player_experience` (host), `player_xp_change` (cancel, the XP taken from a player), `entity_tick_pre` (cancel, not used), `fluid_tank_insert` (host, into the target).
- XP shower: `block_entity_tick` (server tick, the pump), `block_entity_submit` (client, the pipe model), `block_entity_view_distance` (client collect), `fluid_tank_extract` (host, from the block behind), `update_shape` (server replace, neighbour change, the redstone check: the port recomputes power on neighbour change), `block_entity_on_load` (the first power read), `summon` (host, the no-fly orbs), `set_experience_orb` (host, the orb's value, count and age), `particle_key` and `add_particle` (host, the liquid spray), `client_particle_added` (client cancel, the particle setting).
- Orb: `declare_general_entity` (registrar, the id `openblocks:xp_orb_no_fly`), `xp_orb_targeting` (server listen: set following to none), `experience_orb_can_merge` (listen, vanilla merge rules), `experience_orb_merge` (cancel), `player_touch_orb` (host, the pickup), `entity_tick_pre` (cancel, if the port needs to stop the vanilla follow for this type). The fall, the lava rise and the bounce are the entity's own tick.

## Gaps

None for the fluid, tank, drain, shower or orb.

## Open questions

- The shower's `fillFromSide(50, ...)` pulls the whole free space (the Java's `Math.max`). Keep it as the original (pull the free space each cycle) or cap it at 50 mB as the name says? Default in this outline: keep the original.
- The fluid has no block and no item of its own: it has no contract ticket (contracts are per block, item, entity and multiblock). Its behaviour is tested through the tank, drain and shower scenarios.
