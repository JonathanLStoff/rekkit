### World generation

**Entry.** `IC2#generate(Random, chunkX, chunkZ, world, ...)` [ic2\core\IC2.java:1921-1981] is the IWorldGenerator hook. It runs rubber trees first, then copper, tin and uranium ore. Each block of ore is gated by its own `enableWorldGenOre*` flag (default true) and by the ore block being non-null.

**Rubber trees (chunk roll).** Biome is read at the chunk corner `(chunkX*16+16, chunkZ*16+16)`; the biome name is matched by substring (lower case). Tree count `rubbertrees`:
- name contains `taiga`: + `nextInt(3)` (0-2).
- name contains `forest` or `jungle`: + `nextInt(5) + 1` (1-5).
- name contains `swamp`: + `nextInt(10) + 5` (5-14).
- Gate: `nextInt(100) + 1 <= rubbertrees * 2`. Only then `WorldGenRubTree.a(...)` runs at a random x/z inside the chunk.
- Biomes matching none of these: no trees.

**WorldGenRubTree.a (tree spread)** [ic2\core\block\WorldGenRubTree.java:12-30]. Loop while `count > 0`: take a random x/z (each step moves by `nextInt(15) - 7`), walk down from world height to the first solid block, call `grow`. A failed grow costs 3 extra count; every step costs 1.

**WorldGenRubTree.grow** [WorldGenRubTree.java:32-84].
- Needs the sapling's soil under it (`canSustainPlant` with rubber sapling) and air or the sapling at the base; `getGrowHeight` counts air above up to height 8 [lines 86-100]. Height < 2 aborts.
- Trunk height: `h = growHeight`; `height = h/2 + nextInt(h - h/2 + 1)`.
- Trunk: one rubber wood block per level `i < height`. Hole chance starts at 25%: at each level, if `nextInt(100) <= treeholechance`, the hole chance drops by 10 and the wood gets meta `nextInt(4) + 2` (a hole facing one of the four horizontal sides, meta 2-5). Otherwise meta 1 (no hole). Chance steps 25, 15, 5, then -5 (never), so a tree gets at most 3 holes, on its lowest levels. Chance drops even when a hole is placed.
- Leaves around the trunk from level `i > 2` (or other height rule at line 54): a 5x5 square around the trunk at each level, the inner 3x3 always, the edge blocks (not corners) with chance `nextInt(c) == 0`, where `c = i + 4 - height` (min 1). Only in air blocks.
- Top: `height/4 + nextInt(2) + 1` extra leaf blocks stacked above the trunk (only into air).
- Null items: logs a warning and returns false.

**Rubber wood (BlockRubWood).** Texture: sides 44; top/bottom 47 (`d`, `a(int,int)`). When the meta is a hole (`side == meta % 6`), the face is 45 (open hole), or 46 when meta > 5 (resin-filled hole) [BlockRubWood.java:20-33].
- Meta 0-5: hole facing `meta` (1 = no hole, meta 0 = none). Meta 6-11: filled with resin.
- Random tick `b` [BlockRubWood.java:75-85]: only meta >= 6 is touched. With chance 1/200 the resin is removed and the hole stays open (`meta % 6`) and the neighbours are announced. Otherwise a block update is scheduled 100 ticks later (`r_()` = 100).
- Break `a(..., dropBuff)` [BlockRubWood.java:36-53]: `i1` drop rolls, each pass skipped at `nextFloat() > f`. Drops `k1 = a(meta, random, 0)` (the sapling/item from `a(meta, random, 0)`, item type UNCLEAR). When the meta is a hole (`l != 0`) and `nextInt(6) == 0`, one resin item is dropped as well.
- Break neighbour `a(..., a, b)` [BlockRubWood.java:55-73]: every rubber leaves block within 4 blocks (box radius 4) gets meta bit 8 set (`| 8`) so it decays.
- Sustains leaves: always true [BlockRubWood.java:95-97]. `q_()` = 2 and `r_()` = 100 are the wood's values (`r_` is also the tick delay used in `b`; the other meaning is UNCLEAR, not read).

**Rubber leaves (BlockRubLeaves).** Texture `a(int,int)` returns field `cl` (texture index). Sapling drop chance `nextInt(35) == 0` (1 in 35), item `rubberSapling` [BlockRubLeaves.java:43-48]. Harvest `a(..., float, int)` [BlockRubLeaves.java:60-65]: when `!isRemote` and `nextInt(35) == 0`, drops the sapling; meta 0. Leaves vanilla decay via meta bit 8 (set by the wood break above). Side-visibility `a(ym,...)` [56-58]: rubber leaves show a side unless the neighbour is opaque (meta/`c` detail UNCLEAR). Shears: `isShearable` / `onSheared` exist [67-75], not read.

**Rubber sapling (BlockRubSapling).** Random tick `b` [BlockRubSapling.java:30-41] (server only): if the soil does not support it (`d(world,...)`), the sapling is dropped and removed. Otherwise, when the block above has light >= 9 and `nextInt(30) == 0`, it grows (`c`).
- `c(...)` [BlockRubSapling.java:43-45]: `new WorldGenRubTree().grow(world, i, j, k, random)` at the sapling's position.
- Bonemeal: right-click with item `up.aW` (dye) meta 15 (bone meal) [BlockRubSapling.java:61]. Server only. Uses the dye stack (decrement unless creative) and calls `c(...)` (grows the tree at once). Returns false, so the held item still acts.
- Drop when broken: the sapling itself (`getItem` meta 0) [73-75].
- Plant type: `getPlantType` [77-79] (not read; UNCLEAR).

**Ore veins (IC2#generate, lines 1944-1980).**
- `baseHeight = seaLevel + 1` (`IC2.getSeaLevel(world) = world.u.i()`, [IC2.java:2438-2440]).
- `baseScale = round(baseHeight * oreDensityFactor)` (`oreDensityFactor` default 1.0, config key `general.oreDensityFactor`, [IC2.java:293, 433-435]).
- Per chunk: `baseCount = K * baseScale / 64`, then `count = round(gaussian * sqrt(baseCount) + baseCount)` (count can be 0 or negative after the gaussian).
- Veins are `WorldGenMinable` (`aby`) with the ore block and vein size, placed at a random x/z in the chunk and a random y.

| Ore | K (per-chunk base) | Vein size | Y range |
|---|---|---|---|
| Copper | 15 | 10 | `nextInt(40*bh/64) + nextInt(20*bh/64) + 10*bh/64` (bh = baseHeight; a triangle-ish spread, range 10..68 at sea level 63) |
| Tin | 25 | 6 | `nextInt(40*bh/64)` (0 to 40*bh/64) |
| Uranium | 20 | 3 | `nextInt(64*bh/64)` (0 to bh-1) |

- Config flags: `enableWorldGenOreCopper`, `enableWorldGenOreTin`, `enableWorldGenOreUranium`, all `true` by default [IC2.java:278].
- Sea level `getSeaLevel`: `world.u.i()`. Build height: `IC2.getWorldHeight` = `world.O()` [IC2.java:2442-2444]; used for the tree walk only.
- `bh` with default sea level 63 is 64, so the copper y-range is `nextInt(40)+nextInt(20)+10`, and tin is `nextInt(40)`, uranium `nextInt(64)`.


### Explosives

**Dynamite item** [ic2\core\item\block\ItemDynamite.java:11-85]. `ItemDynamite(id, index, sticky)`; stack size 16 (`d(16)`). Two items: plain dynamite and sticky dynamite (`sticky` flag).
- Right-click on air: consumes one (unless creative), plays `random.bow` (0.5, 0.4/(rand*0.4+0.8)), spawns `EntityStickyDynamite` or `EntityDynamite` from the player (server only) [64-79].
- Right-click on a block: plain dynamite places the `dynamiteStick` block on the clicked face (offset by the side) if the target is air and the block can stay there [25-62]. Sticky returns false (no placement) and is thrown instead.
- Dispenser behaviour: `BehaviorDynamiteDispense(sticky)` [BehaviorDynamiteDispense.java:3-13].
- Toolbox storable: yes [82-84].

**Dynamite block** (`dynamiteStick`) [ic2\core\block\BlockDynamite.java]. Meta 1-5 = attached side (1 = west, 2 = east, 3 = north, 4 = south, 5 = floor), not all 0-5 are used by placement; meta 0 = free standing.
- Bounding box per meta [164-181]: side pieces 0.3 wide, 0.6 tall starting at y=0.2; floor piece 0.2 wide, 0.6 tall.
- Must have a solid neighbour on the side it is attached to or below (`b(...)` [29-39]). When support is removed (`a(..., l)` neighbour update [118-152]), it drops into a `EntityDynamite` with fuse 5 if the item can not stay, or explodes if powered by redstone (`world.B`, see [119-121]).
- Redstone ignite `g(world,...)` [73-92]: powered -> explodes (`c(..., 1)`); otherwise orients to a solid neighbour: below first (meta 5), then west (1), east (2), north (3), south (4).
- Random tick `b(...)` [66-71]: meta 0 (free standing) re-runs the orientation step.
- Hit on fire/explosion: `c(world, ..., l)` [109-116] (not read; UNCLEAR detail).
- Drop on break: the `dynamite` item (`a(int, random, int)` [99-101]); count 1, `a(random)` = 0 extra [94-96].
- `k(...)` [103-107] (ignite): spawns `EntityDynamite` at the block centre with `fuse = 5`.

**EntityDynamite** [ic2\core\block\EntityDynamite.java]. Fields: `fuse = 100` (ticks), `sticky`, `inGround`, `owner`, `ticksInAir`, `ticksInGround`. Size 0.5 x 0.5.
- Thrown from player: velocity from look direction, speed 1.0 [34-48; `c(...)` 53-71 applies it].
- Tick `j_()` [88-196]:
  - Smoke (`smoke`) every other tick while `fuse < 100`.
  - `fuse--`; at 0 (server) the entity removes itself and calls `explode()`.
  - Gravity: `-0.04` per tick; drag `0.98` per tick; `* 0.04`/`0.98` on water factor `0.75`. In water: `fuse += 2000` (so it effectively does not go off while wet) and bubbles.
  - Hits a block: stops, `inGround = true`, the stuck position is saved (`stickX/Y/Z`), bounces with `0.75 - rand` on the horizontal and `-0.3` on the vertical.
  - Sticky dynamite in ground: `fuse -= 3` per tick and stops moving while the block at the stuck position is still solid (`p.a(...) != 0` returns early). Sticks to any block face.
  - `ticksInGround >= 200` removes the entity (`x()`) without an explosion.
- `explode()` [210-214]: `PointExplosion` at the entity position, power 1.0, `doExplosionA(1,1,1,1,1,1)` then `doExplosionB(true)`. Small, not the big `ExplosionIC2`.
- `EntityStickyDynamite` [EntityStickyDynamite.java:3-13]: subclass with `sticky = true`.

**Explosive base.** `BlockIC2Explosive` [ic2\core\block\BlockIC2Explosive.java]. Ctor `(id, sprite, manual)`; `canExplodeByHand` is the manual flag. Meta 0 = side texture `cl`, meta 1 = `cl+1`, meta 2+ = `cl+2` [14-20].
- Redstone: powered -> `removeBlockByPlayer(null)` (spawns the entity with `fuse` and `explode`) [22-27]. Neighbour `l > 0` with a block that is `i()` (opaque) and powered -> same [29-33].
- Right-click with flint and steel (`up.i`, `cj`): sets meta 1 (`c(...,1)`), then `removeBlockByPlayer` [64-72]. Other clicks fall through.
- Random tick: falls to zero delay; `k(...)` [39-43] spawns the entity at block centre with `fuse = nextInt(fuse/4) + fuse/8` (randomised ignition delay).
- Drop: `a(random)` = 0 (no item) [35-37].
- `onIgnite(...)` hook (ITNT logs only) [76-77].

**BlockITNT** [ic2\core\block\BlockITNT.java]. Two blocks from the same class: `isITNT` true = industrial TNT (`EntityItnt`), false = the nuke (`EntityNuke`). The nuke is only in the creative list when `IC2.enableCraftingNuke` is set [42-46]; its placement and ignite events are logged [23-35].

**Entities (fuse, power, drop, damage, damage source).** All extend `EntityIC2Explosive` [ic2\core\block\EntityIC2Explosive.java:6-105], which has the defaults `fuse 80`, `explosivePower 4.0`, `dropRate 0.3`, `damageVsEntitys 1.0`, and spawns with a random small hop (`x = 0.2`, random yaw).
| Entity | Fuse (ticks) | Power | Drop rate | Entity damage | Source |
|---|---|---|---|---|---|
| EntityItnt (TNT) [EntityItnt.java:5-13] | 60 | 5.5 | 0.9 | 0.3 | default |
| EntityNuke [EntityNuke.java:8-28] | 300 | `IC2.explosionPowerNuke` = 35.0 [IC2.java:281, config 413-415] | 0.05 | 1.5 | `IC2DamageSource.nuke` |

- Tick [EntityIC2Explosive.java:55-80]: gravity `-0.04`, drag `0.98`, half-speed bounce on the ground. Smoke each tick while burning. At `fuse <= 0` (server) it dies and calls `explode()` (`ExplosionIC2` at the position, `null` exploder, passes the damage source and `igniter`) [82-87].
- Fuse saved as byte `Fuse` [89-95].
- Wrench on the nuke (`EntityNuke#a(qx)` [17-27]): if the player holds an `ItemToolWrench` and it takes damage, the wrench takes 1 damage and the nuke is removed (defuses it, no explosion).
- Not pushable to drop items: `R()` = 0.0 (no pickup visual, UNCLEAR beyond that).

**ExplosionIC2** [ic2\core\ExplosionIC2.java:15-401]. Constructor fields: `power`, `explosionDropRate`, `explosionDamage`, `damageSource`, `igniter`, `dropPowerLimit = 8.0`, `damageAtDropPowerLimit = 32.0`, `accelerationAtDropPowerLimit = 0.7`, `secondaryRayCount = 5` [lines 16-35].
- `doExplosion()` [59-228]:
  1. Does nothing if `power <= 0`. `maxDistance = power / 0.4`, a chunk cache over the box around it.
  2. Collects `md` (players) and `px` (items?) entities within `maxDistance`, sorted by squared distance [85-108]. Only `md` and `px`-class entities are in the list.
  3. Rays: `steps = ceil(pi / atan(1/maxDistance))`. For `phi_n` in `0..2*steps-1` and `theta_n` in `0..steps-1`, `shootRay(x, y, z, phi, theta, power, killEntities)` with `phi = 2pi/steps * phi_n`, `theta = pi/steps * theta_n` [110-120]. `killEntities` is true only when `phi_n % 8 == 0` and `theta_n % 8 == 0`.
  4. Nuke only (`damageSource == IC2DamageSource.nuke`) [122-149]: every player within 100 blocks without complete hazmat (`ItemArmorHazmat.hasCompleteHazmat`) gets hunger for `120 * (100 - d)` ticks (if >= 0) and radiation (`IC2Potion.radiation`) for `80 * (30 - d)` ticks (if >= 0), where `d` is the distance.
  5. Explosion effect via `IC2.network.initiateExplosionEffect` [151].
  6. For each destroyed block: if its stored flag is true (power <= 8 in that ray) particles and drops are generated; drops use `block.getBlockDropped(...)`, each drop passes `nextFloat() <= explosionDropRate`. Drops are grouped per 2x2 chunk-ish cell `(x/2, z/2)` and per (item, meta) and spawned as `px` entity items, max 64 per stack, `pickupDelay = 10` [182-226].
  7. Each destroyed block is set to air, and its `k(...)` (onBlockDestroyed) is called [200-201].
- `shootRay(x, y, z, phi, theta, power, killEntities)` [230-331]: a ray walks in unit steps along `(sin theta cos phi, cos theta, sin theta sin phi)`.
  - Each step: absorption = `0.5`, plus `(blockResistance + 4.0) * 0.3` if the block is not air [240-246].
  - If absorption > 1000 and the block is not in `ExplosionWhitelist`, the absorption is reset to 0.5 (unbreakable blocks are passed through). Otherwise `absorption > power` ends the ray [248-253].
  - Destroyed block: `power > 8` stores it as no-drop (`false`), otherwise stores it with drops (`true`), keeping the first value [255-262].
  - Every 8 steps (`(step+4) % 8 == 0`) with `power >= 0.25` and `killEntities`: entities in a 5-block radius (squared 25) take `damage = 32 * power / 8` (`damageAtDropPowerLimit` is the same formula), and are knocked back `0.7 * power / 8` along the direction from the centre [265-313]. Entities removed from the list when they are dead.
  - `absorption > 10`: spawns 5 secondary rays with power `absorption * 0.4`, random direction, no entity kill [315-319].
  - `power -= absorption`; the ray stops at `y <= 0` or `y >= mapHeight` [321-327].
- Net effect: a nuke (power 35) has rays out to about 87 blocks through air, and bleeds power through each block (resistance + 4) * 0.3 + 0.5. Drop chance is the explosion drop rate, times the block's own drop list.

**Remote** [ic2\core\item\tool\ItemRemote.java:10-132]. `ItemRemote` stack size 1. Linking: right-click a `dynamiteStick` block with the remote adds its position to the remote's NBT list `coords` (x, y, z) and changes the block to `dynamiteStickWithRemote`; the stack shows "Linked to N dynamite" [16-22, 55-75]. Right-click the linked block again to unlink (back to `dynamiteStick`; not linked to this remote: message "This dynamite stick is not linked to this remote, cannot unlink.") [25-35].
- Right-click in air: `launchRemotes` ignites every linked `dynamiteStickWithRemote` (calls its `k(...)` then removes it), clears the list, and uses one player action (`bL.b()`); sound `Tools/dynamiteomote.ogg` [44-53, 77-96].
- Lists are edited by `removeRemote` (keeps the others) and `hasRemote` (exact coords match) [98-131].


### Building blocks

**Scaffold** [ic2\core\block\BlockScaffold.java]. Material `agi` decides the kind: wood (`agi.d`), iron (`agi.f`). Strengths: standard 2 (wood), 5 (iron, `standardIronStrength`); reinforced 5 (wood), 12 (iron) [lines 12-15, getters 40-46].
- Stored strength is the block meta (0..reinforced). Texture: sides (side < 2) `cl+1`, others `cl` [57-59].
- Strength from neighbours `getStrengthFrom` [207-219]: base 0; if the block below the chain is a pillar (`isPillar`, solid support under a column of scaffolds [166-172]) base is `standard + 1`; then max over the five neighbours (below, +x, -x, +z, -z) via `compareStrengthTo` [221-231], which reads a neighbouring scaffold's meta capped at reinforced. Result = max - 1. So one step away from a pillar gives 2 (standard), two steps gives 1, and so on; a result of -1 or less removes the block.
- Support is re-checked after 1 tick (`tickDelay = 1`) on neighbour change [174-176, 233-235, 182-205]. Removal drops one scaffold item. A reinforced scaffold that loses its pillar drops its reinforcement item (2 sticks for wood, iron fence for iron) [182-193, 97-111].
- Placement [113-141]: right-click on an existing scaffold stack with 2 sticks (wood) or 1 iron fence (iron) reinforces it (meta = reinforced, stick count -2 for wood, -1 for iron) only when it is a pillar.
- Placing a scaffold block on a stack [143-160]: walks up to the top of the column, and places only when `canPlace` (`b(...)`, [162-164]: strength `> -1`) and below world height.
- Collision [69-81]: while the player stands on it, horizontal motion is held: falling speed clamped at -0.15 and forward movement pushes to at least 0.2 when the forward key is down.

**Iron fence / pole fence** [ic2\core\block\BlockPoleFence.java]. Used for `BlockIC2Fence` (wood-type, `cB != agi.f`) and the iron fence (`cB == agi.f`). Only the iron fence has the magnetizer-like effect.
- Collision box per side: a 0.125 square post (y 0..1) plus two 0.1875-tall bars at y 0.375 and 0.75 on each connected side [84-150]. Ray hits use the same boxes (`a(yc,...)` [84-150]).
- Metal boost `a(yc,...,lq entity)` [156-192]: only for `agi.f` fences that are a pole (`isPole`, [152-154]), and only for a player. Needs redstone power (meta > 0) and metal shoes (boots id `up.ag`, `up.ao`, `up.ac`, or a `IMetalArmor` that says so):
  - powered + metal shoes: meta decreases by 1 per tick, `x += 0.075` (vertical speed on a ladder-like climb); if `x > 0` it is multiplied by 1.03 and the fall is cancelled. Climbing speed capped at 0.3 while in water, else 1.5.
  - not powered or no shoes, in water: falling is slowed (`x *= 0.9` when below -0.25), otherwise the fall is cancelled.
  - So the redstone power on the fence is a charge; each tick of boosting uses one unit of meta.

**Rubber sheet** [ic2\core\block\BlockRubberSheet.java:7-176].
- Not a cube: `b()` = false (no opaque face), `c()` = false.
- Supported only if a neighbour on one of the four sides is a supporter (`b(...)` [27-32]); support is re-checked on neighbour change (`a(..., l)` [140-149]: meta 1 becomes 0 and the sheet breaks if unsupported).
- Bounce [151-175]: an entity standing above a non-solid below (`!t(i, j-1, k)`):
  - A player standing on a sheet that cannot hold the weight (`canSupportWeight` [38-138], not read in full) breaks it.
  - If `entity.x <= -0.4` (falling), the fall is reversed: fall-no-damage (`S = 0`), horizontal speed x1.1, vertical speed x1.1. Multiplier on the fall: `-1.3` for a flying player, `-0.1` for a sneaking player, `-0.8` for others and non-players.
  - Note: only `x` (vertical) is reversed. The sheet does not bounce a player who is still rising.

**Foam and wall** [ic2\core\block\BlockFoam.java, BlockWall.java].
- Foam (`BlockFoam`, `BlockTex`) is a construction foam: solid-like but non-cube. Right-click with the `amq.H` (sand?) item named by `cm` (construction foam item; UNCLEAR id) converts the clicked block to `constructionFoamWall` with meta 7 [57-73].
- Setting time: each random tick of the foam block, if `light * 6 >= nextInt(1000)` (light = `world.m(...)`, the light level at the block, 0-15), it becomes `constructionFoamWall` with meta 7. Otherwise the next check is scheduled in 500 ticks (`r_() = 500`) [46-55]. So at light 15 it sets in roughly 1/6 of the tries at once; at light 0 it never sets.
- Placement support: `b(...)` [75-78]: a foam block can only be placed where the target is air, the construction foam itself (`amq.au`), or a replaceable block (`g(...).d()`).
- Drops: none (`a(Random)` = 0) [26-28].
- Wall (`BlockWall`, `IPaintableBlock`): meta is the colour (0..15). Painting with a colour item calls `colorBlock` [35-43]: sets the meta to the colour and announces the change; returns false if the colour is already set. Texture: side `a(side,meta)` = `cl` and top/bottom `d(...)` index (not read; UNCLEAR beyond the side texture being the same for all meta) [21-28]. Drop: `f_(i)` = item of meta `i` (the coloured wall item) [45-47, 49-51].

**Door** [ic2\core\block\BlockIC2Door.java:5-39]. Two sprite indices: `spriteIndexTop`, `spriteIndexBottom`, plus an item drop override `itemDropped` (`setItemDropped`). Texture: `a(side, meta)` [24-26] and `d(world, ...)` [28-30] (side-dependent), `getTextureFile()` [36-38]. Drop: `a(meta, random, fortune)` [32-34] (the door item; count and reinforced variant UNCLEAR, not in this class).
- Reinforced door: not in this class; UNCLEAR where it is defined (search needed; not read).

**Barrel and booze** [ic2\core\block\BlockBarrel.java, TileEntityBarrel.java, ic2\core\item\ItemBooze.java].
- Block: `BlockBarrel` [10-65]. Texture: sides 28 (`side < 2`), others 44 [28-30]. Right-click: `TileEntityBarrel.rightclick(player)` (opens the fluid/item interaction, 127 lines, not read) [32-34].
- Break [36-53]: if a tree tap was placed on a side (`treetapSide > 1`), the tap item drops and the side is reset, plus 1 mB drained (`drainLiquid(1)`). Otherwise the barrel drops as a barrel item with meta `calculateMetaValue()` (its contents), and the block becomes a scaffold (`Ic2Items.scaffold`) [36-53].
- Contents are encoded in one meta value [TileEntityBarrel.java:376-411].
  - Beer (`type == 1`): `timeRatio` 3 bits, `hopsRatio` 3 bits, `solidRatio` 5 bits, `boozeAmount - 1` 2 bits, then `type` (2 bits). Not "detailed" (hidden ratios).
  - Rum (`type == 2`): `progress` (0-100) 5 bits, `boozeAmount - 1` 2 bits, `type`.
  - Empty: meta 0.
- Ageing of rum: `timeNedForRum(amount) = int(1200 * amount * 0.95^(amount-1))` ticks for a full ageing [413-415]. Progress `age * 100 / timeNedForRum` capped at 100 [398-400]. Loaded from meta in `set(value)` [18-35].
- Beer ratio changes (`alterComposition` [224-244], run per brewing step): `timeRatio` 0 resets `age`; `timeRatio` 1 becomes 0 with 1/2 chance, else 5 with 1/4 chance; `timeRatio` 2 becomes 5 with 1/2 chance; `timeRatio > 2` becomes 5 (5 = "Dragonblood/black stuff" in the names list; see below). Names: `timeRatio` 0 "Brew", 1 "Youngster", 2 "Beer", 3 "Ale", 4 "Dragonblood" [ItemBooze.java:8].
- Solid ratio names 0-6 `Watery` to `Stodge`; hops ratio `Soup` to `Black`. Base duration (potion ticks) per solid ratio: 300, 600, 900, 1200, 1600, 2000, 2400 [ItemBooze.java:6-9].
- Drinking beer [ItemBooze.java:40-105], `type == 1`:
  - `timeRatio == 5` ("black stuff"): `drinkBlackStuff(player)` [132-151, not read].
  - Otherwise: food-ish saturation effect `cc().a(6 - hops, solidRatio * 0.15)`; `max = int(intensity * hops * 0.5)` where `intensity = baseIntensity[timeRatio]` ({0.4, 0.75, 1.0, 1.5, 2.0}); `duration = baseDuration[solidRatio]`. Effects (obfuscated potion ids, meanings UNCLEAR): effect `ll.f` with `max` and `intensity`, and then extra effects depending on the level of the existing effect `ll.f` (`level`): `ll.g`; `ll.d` at max/2; `ll.m` at max-1; `ll.k` at 0; and at level > 3 an instant effect `ll.i` for 1 tick.
- Drinking rum [type == 2]: if `progress < 100`, `drinkBlackStuff`. Otherwise `ll.n` (level 0), `ll.m` (max 2), with `ll.q` and `ll.k` added when prior levels exist. Duration 600, stackability 2.0 (`rumDuration`, `rumStackability`).
- `amplifyEffect(player, potion, max, intensity, duration)` [107-130]: if the potion is absent, it is added with duration and amplifier 0. Else the remaining duration is extended by `duration`, capped at `(duration * (1 + intensity*2) - remaining) / 2`, and the amplifier is raised by 1 while below `max`.
- Result of drinking: an empty mug (`mugEmpty`) [104].

**Not read yet (section 3 gaps):** `TileEntityBarrel#rightclick` (96-222), `enforceUndetailed` (281-352), `alterComposition` callers, the `drinkBlackStuff` effect (132-151), reinforced door definition, `BlockRubberSheet#canSupportWeight` (38-138), potion id meanings `ll.*`.


### Crops (partial)

**Tile entity tick** [ic2\core\block\TileEntityCrop.java:121-171] (server only). `tickRate = 256` (char); fields `ticker`, `growthPoints`, `humidity`, `nutrients`, `airQuality` [20-28].
- Environment refresh: humidity at `ticker % (tickRate*4) == 0`; nutrients at `(ticker + tickRate) % (tickRate*4) == 0`; air quality at `(ticker + 2*tickRate) % (tickRate*4) == 0` [123-133].
- Unplanted (`id < 0`): if upgraded, it tries `attemptCrossing()` first; otherwise each tick 1/100 chance to become weed (`IC2Crops.weed`, size 1) unless `hasEx()`; the storage `exStorage` decays 1/10 per tick [135-147].
- `crop().tick(this)`; then if `crop().canGrow(this)`: `growthPoints += calcGrowthRate()`; when `growthPoints >= crop().growthDuration(this)`: reset points to 0, `size++`, dirty [149-157].
- `nutrientStorage` and `waterStorage` each lose 1 per tick [159-165].
- Weed spread: if the crop is weed and `nextInt(50) - statGrowth <= 2`: `generateWeed()` [167-169].

**Growth points** `calcGrowthRate()` [TileEntityCrop.java:825-849]:
- `base = 3 + nextInt(7) + statGrowth` (3-9 plus growth).
- `need = (tier - 1) * 4 + statGrowth + statGain + statResistance` (min 0).
- `have = crop.weightInfluences(this, humidity, nutrients, airQuality) * 5`.
- If `have >= need`: `base = base * (100 + (have - need)) / 100`.
- Else `neg = (need - have) * 4`. If `neg > 100` and `nextInt(32) > statResistance`: the crop is reset (dies). Otherwise `base = base * (100 - neg) / 100`, min 0.

**Environment values.**
- Humidity `updateHumidity()` [746-758]: biome bonus (`Crops.getHumidityBiomeBonus(biome)`) + 2 if the block above the soil (`y-1`) has light >= 7 (note: `m - 1` is the block below the crop; the check is `h(x, y-1, z) >= 7`, read as the meta of the soil block) + 2 if `waterStorage >= 5` + `(waterStorage + 24) / 25`.
- Nutrients `updateNutrients()` [760-769]: biome bonus (`Crops.getNutrientBiomeBonus`) + 1 for each of up to 3 blocks of `amq.y` (the id `cm` for the ore/dirt-type block; UNCLEAR which block) at `y-2..y-4` + `(nutrientStorage + 19) / 20`.
- Air quality `updateAirQuality()` [771-799]: height term `(y - 64) / 15`, clamped 0..4; plus `fresh / 2` where `fresh` starts at 9 and drops for each solid block or other crop in the 2x2 area at the crop's level (`x` in `[l-1, l+1)`, `z` in `[n-1, n+1)`); plus 2 if the block above (`y+1`) is open to sky (`k(...)`). Stored as byte.
- `Crops` biome bonuses: `addBiomeBonus(biome, humidity, nutrients)` [api\Crops.java:9-20].

**Crossing** `calculateRatioFor(a, b)` [TileEntityCrop.java:312-358]:
- Same card: 500.
- Five stats: difference `c = |a.stat(i) - b.stat(i)|` is scored with a switch that falls through: `c >= 3` (default) gives +2 net, `c == 0` gives +3, `c == 1` gives +1, `c == 2` gives 0. Surprising: the default case nets +2, larger than the c == 2 case. UNCLEAR whether this is intended; it reads as fall-through in the decompile.
- +5 per matching attribute string (case-insensitive) between the two cards.
- Tier: if `b.tier < a.tier - 1`: -2 per tier below; if `b.tier - 3 > a.tier`: `-(b.tier - a.tier)`. Result floored at 0.
- `attemptCrossing()` [223-310] and `askCropJoinCross` [360-384]: not read (UNCLEAR how the ratio is used for the pick).

**Weed spread** `generateWeed()` [TileEntityCrop.java:173-212]. The four-way switch has no `break`, so it falls through: pick 0 leaves x, z unchanged (x+1, x-1, z+1, z-1 nets to zero); pick 1 gives x-1; pick 2 gives the same spot; pick 3 gives z-1. Surprising: only 1 in 4 moves the target west or north; the others target the crop itself. Then:
- If the target is a crop: it is overwritten by a weed-free crop (`id = 0`, `size = 1`) when the target is empty (`id == -1`), or when it is not a weed, `nextInt(32) >= statResistance`, and it has no ex-storage. Its growth stat becomes `max(own, target's)` and +1 with 1/2 chance, cap 31 [190-203].
- If the target is air and the block below is grass-like (`amq.y.cm`, `amq.x.cm` or `amq.aD.cm`): the grass becomes `amq.x` and a `amq.aa` (weed-type) block is placed at the target with meta 1 [205-210]. UNCLEAR which vanilla block ids these map to.

**Other crop entry points** (read the names, not the bodies): `leftclick` [386], `pick` [405], `rightclick` [459-555], `applyBaseSeed` [557], `tryPlantIn` [581], `applyFertilizer` [600], `applyHydration` [609], `applyWeedEx` [628], `harvest` [660]. Not read.

**Crop cards (the table, partial).** `CropCard` base [ic2\api\CropCard.java:5-222] has abstract `name()`, `tier()`, `stat(i)`, `attributes()`, `getSpriteIndex(crop)`, `canGrow`, `canBeHarvested`, `getGain`, `tick`, `isWeed`; `growthDuration` and `weightInfluences` have defaults [58-66]. Card classes live in `ic2\core\block\crop\` (one file each). Tiers read from their `tier()` (grep only):

| Card (file) | Name | Tier | Other fixed values seen |
|---|---|---|---|
| CropPumpkin.java:19-20 | Pumpkin | 1 | discoveredBy "Notch" (`CropPumpkin.java:15`) |
| CropMelon.java:19-20 | Melon | 2 | discoveredBy "Chao" (`CropMelon.java:15`) |
| CropColorFlower.java:30-31 | (colour flower) | 2 | |
| CropAurelia.java:13-14 | Aurelia | 8 | |
| CropCocoa.java:18-19 | Cocoa | 3 | discoveredBy "Notch" |
| CropCoffee.java:19-20 | Coffee | 7 | discoveredBy "Snoochy" |
| CropFerru.java:14-15 | Ferru | 6 | |
| CropHops.java:14-15 | Hops | 5 | a `return 600` at line 48 (method not checked) |
| CropNetherWart.java:19-20 | Nether Wart | 5 | discoveredBy "Notch" |
| CropRedWheat.java:18-19 | Redwheat | 6 | discoveredBy "raa1337"; `return 600` at line 82 (method not checked) |

- Not done: the other crop files (about 25 more), `stat(i)` per card, `canGrow`, `getSpriteIndex` per size, growth points per card, gain, drop chance, `attributes()`. The `return N` values in each `stat`/`getSpriteIndex` switch are not decoded (UNCLEAR which is which).
- `CropCard#growthDuration` default and `weightInfluences` default: [58-60, 64-66] not read in full.

**Not read in the crops section:** `BaseSeed` (`ic2\api\BaseSeed.java:3-19`, fields `id, size, statGrowth, statGain, statResistance, stackSize`), `ItemCropSeed`, `ItemCropnalyzer`, `TileEntityCropmatron` (`ic2\core\block\machine\tileentity\TileEntityCropmatron.java:17-216`), `ContainerCropmatron`, `BlockCrop` (`ic2\core\block\BlockCrop.java:8-102`), `TileEntityCrop#attemptCrossing`, `#rightclick`, `#harvest`, `#pick`, `#getNetworkedFields`.

