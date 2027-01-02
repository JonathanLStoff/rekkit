# Equivalent Rust 2 (1.2.5): tools, armour, klein stars, bags, lenses

Source: `assets/decompiled/EE2ClientV1.4.6.5`. Common base (charge, toggle, keys, fuel, loot ball list): `items.md`. Ids: `equivalent_rust_2:<snake_name>`.
Block letters used below (from letters.json): `pb.u` grass_block, `pb.v` dirt, `pb.K` oak_leaves, `pb.W` cobweb, `pb.ab` white_wool, `pb.X` short_grass, `pb.Y` dead_bush, `pb.bu` vine, `pb.ag` red_mushroom, `pb.aA` farmland, `pb.aN`/`pb.aO` redstone_ore (lit/unlit), `pb.F` gravel, `pb.aS` snow, `pb.aU` snow_block, `pb.aW` clay, `pb.bc` soul_sand, `pb.E` sand, `pb.z` bedrock, `pb.ap` obsidian, `pb.J` oak_log, `pb.H` iron_ore, `pb.G` gold_ore, `pb.I` coal_ore, `pb.N` lapis_ore, `pb.O` lapis_block, `pb.w` cobblestone, `pb.t` stone, `pb.Q` sandstone, `pb.ao` mossy_cobblestone, `pb.aj` smooth_stone, `pb.ak` smooth_stone_slab, `pb.ai` iron_block, `pb.ah` gold_block, `pb.aw` diamond_ore, `pb.ax` diamond_block, `pb.aT` ice, `pb.bb` netherrack, `pb.x` oak_planks, `pb.an` bookshelf, `pb.au` chest.
Unverified letters: `qk.ad`, `qk.ae`, `qk.af`, `qk.ag` (crop-like items, `qk.ag` is red_mushroom), `my.X`, `gs.Y`, `qk.X`, `qk.Y`: not in the letter table's block set as read here (NOT READ in full).

## Dark matter tools (common)

Base class `ItemDarkTool` (`ee\ItemDarkTool.java`) for pickaxe, spade, hoe, shears, hammer. Axe and sword extend `ItemEECharged` directly.
- All dark tools: maxCharge 2 (`super(i, 2, ...)`), stack size 1.
- Durability (base formula): canActivate true for all dark tools except the axe (`ItemDarkTool#a()` returns true, `ItemDarkAxe#canActivate` false, `ItemDarkSword#a()` true). Max damage 44 for canActivate tools (k=1), 21 for the axe (k=0).
- Weapon damage vs entities: `k + 3` from the constructor (ItemDarkTool#ctor). Pickaxe 9, spade 7, hoe 9, shears 12, hammer 15. Sword 12 fixed. Axe 1 (base).
- Hit a mob: returns true, no durability loss (ItemDarkTool#a(stack, living, living)).
- Toggle key: every dark tool overrides `doToggle` as empty. The active bit is never set, so toggle does nothing.
- Passive/active/held: empty (ItemDarkTool#doPassive, doActive; ItemDarkAxe#doPassive/doActive/doHeld empty).
- Mining speed (two-argument `a(stack, block)`): base ItemDarkTool gives 14.0 for a block in the tool's list, 1.0 otherwise. Overrides listed per tool below.
- Each tool has a 3-argument `getStrVsBlock(stack, block, meta)` (pickaxe, hammer). Nothing in the class calls it; whether the engine calls it is NOT READ. Recorded as an alternative below.
- Tool mode (pickaxe, spade): key Extra (`doAlternate`) calls `EEBase.updateToolMode(player)`. Modes 0 none, 1 tall, 2 wide, 3 long. The cycle order and mode storage are NOT READ (EEBase).
- Mining hook (`a(stack, i, j, k, l, living)`, block broken by hand): if mode != 0, run the impact below. Impacts cost no fuel and need no charge (see pickaxe).
- Sounds: `ee.sound.flash` (volume 0.8, pitch 1.5) on use. Smoke `largesmoke` and `explode` particles, each 1 in 8, per block broken (`world.r.nextInt(8)`).
- Drops: every broken block goes to the item's loot-ball droplist (`addToDroplist`); `ejectDropList` spawns the loot ball at the end (see items.md, loot ball).

### Dark matter pickaxe (`ItemDarkPickaxe.java`)
- Breaks: ore blocks (`EEMaps.isOreBlock`) for vein mining; list below for the hand-mining speed.
- Mining speed (2-arg `a`): inherited from ItemDarkTool, 14 for blocks in the list: pb.w, pb.aj, pb.ak, pb.t, pb.Q, pb.ao, pb.H, pb.ai, pb.I, pb.ah, pb.G, pb.aw, pb.ax, pb.aN, pb.aO, pb.aT, pb.bb, pb.N, pb.O, pb.ap. Otherwise 1.
- Alternative 3-arg `getStrVsBlock(stack, block, meta)` (NOT CONFIRMED as used by the engine): bedrock-like pedestal meta 0 or stone meta 8 returns 1200000; blocks with material `acn.e` or `acn.f` give 12 + 12*charge (charge 0: 12); other blocks give the 2-arg value. `ItemDarkPickaxe#getStrVsBlock`.
- Damage: 9 (k=6 plus 3).
- Charge 0: right click on a block does nothing except the mining hook (which does nothing at charge 0 for ore).
- Right click on a block (`a(stack, player, world, i, j, k, l)`): client returns false. Charge >= 1 required, else false. Clears droplist. If the block is an ore (`isOre`): vein mine (below). Returns true.
- Release (`doRelease` -> `doBreak`): needs charge > 0. For each block in the cube of radius 2 around the player (5x5x5), if ore: vein mine with flag true (swing arm). Then the droplist ejects at the player's position.
- Vein mine (`startSearch` + `doBreakS`): bedrock: message "Nice try. You can't break bedrock." (no break). Else sound flash, `doBreakS`: breaks the origin block, then recurses into all 26 neighbours with the same block id (for redstone_ore pb.aN and pb.aO, either id counts). Costs no fuel, no charge. Droplist ejects at the player.
- Mining hook (mode impacts, free, no charge check; each uses `canBreak` and `scanBlockAndBreak`):
  - Mode 1 "tall" (`doTallImpact`): the two blocks at offset -1 and +1 along one axis around the broken block. If the look direction `l` is 0 or 1 (up or down), the axis is x (if heading is not 2 or 4) else z. If horizontal, the axis is y.
  - Mode 2 "wide" (`doWideImpact`, uses heading): the two blocks at -1 and +1 along z, or along x when heading is 2 or 4.
  - Mode 3 "long" (`doLongImpact`, uses direction): the two blocks at distance 1 and 2 in the look direction (0 -y, 1 +y, 2 +z, 3 -x, 4 -z, 5 +x).
  - `canBreak(block, meta)`: block exists, is solid (`b()`, NOT READ), has no tile entity, is not bedrock, has a material (`cd` not null), and is in the list or `a(pb)`. `a(pb)` is true for: pb.ap; pb.ax, pb.aw; pb.ah, pb.G; pb.ai, pb.H; pb.O, pb.N; pb.aN, pb.aO; or material `acn.e` or `acn.f`.
- Alt use: `doAlternate` -> `EEBase.updateToolMode`. Toggle: empty. Left click: nothing.

### Dark matter spade (`ItemDarkSpade.java`)
- Mining speed: 2-arg inherited (14 for pb.u, pb.v, pb.bc, pb.E, pb.F, pb.aS, pb.aU, pb.aW, pb.aA; else 1). No 3-arg getStrVsBlock.
- Damage: 7.
- Charge 0: right click does nothing (returns false).
- Right click on a block (charge >= 1):
  - If the clicked block is pb.F (gravel): vein mine it (`startSearch`, no bedrock check): break it, then recursively break every 3x3x3 neighbour with the same id (`doBreakShovel`/`doBreakShovelAdd`). Each block costs 1 fuel (ConsumeReagent when fuel < 1). Smoke at y+1. Droplist ejects at the clicked block. Returns true.
  - Otherwise, area: sound flash, swing arm. The square at the clicked block's y, x and z in -c..c (c = charge). Shifted by c toward the block: face 2 adds c to z, face 3 subtracts c from z, face 4 adds c to x, face 5 subtracts c from x. Faces 0 and 1: no shift.
  - Each block passing `canBreak`: if fuel < 1, ConsumeReagent (message only on the corner x == c and z == c, first time). If fuel > 0: add drops, set air, smoke/explode. The fuel is NOT decremented in this loop (as written), so the area costs only the refill: about one ConsumeReagent per use when fuel is below 1.
  - Droplist ejects at the clicked block.
- `canBreak`: block exists, no tile entity, not bedrock, material not null; in list, or material `acn.b`, `acn.c`, `acn.o`, `acn.v`, or `acn.y` (NOT READ which materials these are).
- Release: no override in the spade, so the base (ItemEECharged `doRelease`) does nothing (NOT READ base body; base is documented empty in items.md).
- Extra key: `EEBase.updateToolMode`. Toggle: empty.
- Mode impacts: same as pickaxe (`doTallImpact`, `doWideImpact`, `doLongImpact`).

### Dark matter axe (`ItemDarkAxe.java`)
- Extends ItemEECharged directly. Max charge 2. Canactivate false: max damage 21.
- Mining speed (2-arg `a(stack, block)`): if material `acn.d` (wood): 14 + 2*charge. Else base (ItemEECharged 2-arg `a`, NOT READ).
- Damage: weapon 1 (no override). Hit: base.
- Release (`doRelease`): sound flash (0.8, 1.5). If not client: `doBreak`.
- Right click on air (`a(stack, world, player)`): sound flash; server only: `doBreak`. Returns stack.
- Right click on block (`a(stack, player, world, i, j, k, l)`): sound flash always (before the client check, client returns false). Charge >= 1 (else false). Origin = clicked block. Same tree area as `doBreak`, origin at the clicked position. Returns false.
- Tree area (from origin; charge c): x in -2c+1 .. 2c-1, z in -2c+1 .. 2c-1, y from 2c+1 down to -2. For each block that is wood (`EEMaps.isWood`) or leaf (`EEMaps.isLeaf`):
  - If fuel < 1, ConsumeReagent (message on the corner x == c and z == c, first time).
  - If fuel > 0: drop, set air. Fuel -1 unless the block is a leaf (leaves are free). Smoke/explode 1 in 8.
- Droplist ejects at the origin (not int-rounded: `ejectDropList(world, stack, originX, originY, originZ)`).
- Passive, active, held, alternate, left click, toggle: all empty.

### Dark matter sword (`ItemDarkSword.java`)
- Extends ItemEECharged. Max charge 2, stack size 1. Weapon damage 12 (fixed). Hit mob: 12 + 2*charge is applied by the area hit, not by `a(entity)`.
- Mining speed (2-arg): 15 for pb.W (cobweb), else 1.5. `a(pb)`: true only for pb.W.
- Left click on pb.W (`a(stack, i, j, k, l, living)`): drops the cobweb as its item (meta from the world) via `EEProxy.dropBlockAsItemStack`.
- Right click (`a(stack, world, player)`): client returns stack. Server: `player.c(stack, 72000)` starts a use action with duration 72000 ticks; use animation `aaq.d` (the enum for the use action, NOT READ which).
- Release (`doRelease`): sound flash (0.8, 1.5). Server: `doBreak`.
- `doBreak` (charge c):
  - Pay levels: loop tempCharge 1..c. Each level calls the local `ConsumeReagent(1, stack, player, msg)`: needs 16 fuel; if fuel >= 16, subtract 16 and succeed; else call the base ConsumeReagent (items/Klein) until fuel >= 16, then subtract 16. If a level fails, tempCharge-- and break.
  - After the loop, tempCharge = c+1 if all c levels were paid (loop quirk), else the number of levels paid.
  - If tempCharge < 1: return (no swing, no hit).
  - Swing arm. Radius R = tempCharge/1.5 + 2 (double), box centred on the player.
  - Each living entity in the box: if `EEBase.getSwordMode(player)` (NOT READ) or it is class `yy` (NOT READ what it is): damaged by the player's attack source for 12 + 2*c.
- Toggle, alternate, passive, active: empty (no overrides beyond ItemDarkSword#doToggle).
- Max damage: canActivate true (a() true): 44.

### Dark matter hoe (`ItemDarkHoe.java`)
- Mining speed (2-arg): if material `acn.c` or `acn.b` (NOT READ which): 14 + 4*charge (divided by 10 if the static `breakMode` flag, which is never set true in this class). Else base 14 for pb.v, pb.u; else 1.
- Damage: 9. Hit mob: base.
- Passive, held (empty), `a()` canActivate true: 44 max damage.
- Release (`doRelease`): sound flash; server: `doBreak`.
- Air click (`a(stack, world, player)`): sound flash; server: `doBreak`.
- `doBreak` (charge c; if c == 0 nothing): centre x = playerX, z = playerZ, y = playerY - 2. For x and z in -(c*c)-1 .. c*c+1:
  - If the block above is a crop (`qk.ad`, `qk.ae`, `qk.af`, `qk.ag`, `my.X`, `gs.Y`): harvest it (`pb.m[top].a(...)` with fortune 1), set air. Tillage is then skipped for this column.
  - If the block above is air and the block at the centre row is pb.v or pb.u: fuel rule (ConsumeReagent when < 1), then if fuel > 0: set block to id 60 (farmland in 1.2.5), fuel -1, smoke/explode 1 in 8.
- Right click on block (`a(stack, player, world, i, j, k, l)`): sound flash always. Client false.
  - Charge > 0: if the clicked block is one of the crop ids, use y-1. Same area as `doBreak` but the origin is the clicked block (y = j). Crops above are harvested and the tillage runs (fuel per tilled block: 1 fuel). Returns false.
  - Charge 0 (vanilla-like): if player is not allowed to edit (`player.e(i,j,k)` false), return false. If the clicked block is pb.v, till. If it is pb.u with air above and the side is not 0 (not bottom), till. Till: sound of `pb.aA` (farmland), set block to pb.aA. Returns true on till, else false.

### Dark matter shears (`ItemDarkShears.java`)
- Extends ItemDarkTool. Charge max 2, max damage 44. Weapon damage 12. Hit on a sheep (`cu`) or mooshroom (`of`) by `a(stack, living)` damage: 1 (`a(entity)` returns 1 for those; otherwise 12).
- Mining speed (2-arg): 15 for pb.bu (vine), pb.K (oak leaves), pb.W (cobweb); 5 for pb.ab (white wool); else ItemDarkTool (14 in list, 1 else). Ids in list: pb.K, pb.W, pb.ab.
- Mining hook (block broken by hand, `a(stack, i, j, k, l, living)`): if the block is a leaf (`EEMaps.isLeaf`) or one of pb.bu, pb.W, pb.X, pb.Y (qk.X, qk.Y? the code uses `qk.X` and `qk.Y` here too, NOT READ), drop the block itself as its item (oak leaves with meta `lastMeta & 3`). Debug println "Dropping a leaf!" (not repeated).
- Release (`doRelease`): sound flash; server: `doBreak`. Air click: sound flash; server: `doBreak`.
- `doBreak` (charge c; 0 does nothing): cube of radius c+2 (side 2c+5) centred on the player (int coords). Each block that is leaf or pb.bu, pb.W, pb.X, pb.Y: if fuel < 1, ConsumeReagent (message off). If fuel > 0: add to droplist (meta & 3 for oak leaves, else & 15), fuel -1, set air, smoke/explode 1 in 8. Droplist ejects at the player.
- Right click on block (`a(stack, player, world, x, y, z, l)`): client false. Charge > 0: same cube (radius c+2, centred on the clicked block). For each matching block: if it is NOT a leaf/pb.bu/pb.W/pb.X/pb.Y it adds its `getBlockDropped` list; if oak leaves, adds oak leaves with meta & 3; otherwise adds the block item with its meta. Fuel -1 per block **with no ConsumeReagent call**: the branch only runs when fuel < 1, so fuel goes negative (as written). Sound flash (0.8, 1.5). Returns false.
- Hit mob (`a(stack, living, attacker)`): if attacker is a player: sheep not sheared: `doShear`; then target `k(1)` (NOT READ, likely a 1-damage hit). Mooshroom: `doShear`, then `k(1)`.
- `doShear(stack, world, player, entity)`:
  - Charge c > 0: each shear costs 10 fuel. ConsumeReagent up to 3 times whenever fuel < 10. Loop while fuel >= 10 and shears < c: fuel -10, shears++, refill as above. If shears > 0: swing, sound flash.
    - Sheep (`cu`): clone chance = shears percent (`nextInt(100) < shears`): spawns a new sheep at a mirrored offset position above the ground (searches y-5..+5 for air above solid). Sheep set sheared. Wool drop: one EntityItem of white wool (pb.ab), count 3 + rand(2) + c/8, colour meta = sheep colour.
    - Mooshroom (`of`): clone chance as above (new mooshroom). Mooshroom set to dead (`A()`, NOT READ). A cow (`un`) spawns at its position with its colour/variant copied. `largeexplode` particle. Mushrooms: count 5 + rand(2) + c/8 BUT the EntityItem is created and never added to the world (`new fq(...)` without spawn), so no mushroom drops with charge > 0.
  - Charge 0: sheep: sheared; wool count 3 + rand(2) as one EntityItem (spawned). Mooshroom: dead; cow spawned; `largeexplode`; 5 red mushrooms (`pb.ag`) spawned as EntityItems.
- Passive, active, alternate, left click, toggle: empty.

### Dark matter hammer (`ItemDarkHammer.java`)
- Extends ItemDarkTool. Charge max 2, max damage 44. Weapon damage 15.
- Mining speed (2-arg, not overridden): ItemDarkTool 14 for its list, 1 else. Alternative 3-arg `getStrVsBlock`: material `acn.e` with charge > 0 gives 30; material `acn.e` at charge 0 gives 14; else the 2-arg value. (Not confirmed as engine-used.)
- Hit mob: returns true (no durability use).
- Block hook (`a(stack, i, j, k, l, living)`): if the player has hammer mode on (`EEBase.getHammerMode(player)`, NOT READ), `doMegaImpact` at the block with direction `EEBase.direction(player)`. Returns true.
- `doMegaImpact` (no fuel): clear droplist. For offsets A, B in -1..1 except (0, 0): plane from direction l: l 0 or 1 gives x and z (horizontal plane), l 2 or 4 gives x and y, l 3 or 5 gives y and z. Break each block passing `canBreak` (`scanBlockAndBreak`: drop items, set air, smoke/explode 1 in 8). Droplist ejects at (i, j+0.5, k).
- `canBreak(block, meta)`: block not null, `b()` true (NOT READ), not tile entity, not pb.z (bedrock), material not null, then: material `acn.e` -> true; else in list: pb.w, pb.t, pb.Q, pb.ao, pb.H, pb.ai, pb.I, pb.ah, pb.G, pb.aw, pb.ax, pb.aN, pb.aO, pb.aT, pb.bb, pb.N, pb.O, pb.ap (the constructor list).
- Right click on block (`a(stack, player, world, i, j, k, l)`): client false. Charge > 0: clear droplist, swing, sound flash (0.8, 1.5). Break area; axes depend on the face l:
  - x from -c*(l==5 ? 2 : l==4 ? 0 : 1) to c*(l==5 ? 0 : l==4 ? 2 : 1).
  - y from -c*(l==1 ? 2 : l==0 ? 0 : 1) to c*(l==1 ? 0 : l==0 ? 2 : 1).
  - z from -c*(l==3 ? 2 : l==2 ? 0 : 1) to c*(l==3 ? 0 : l==2 ? 2 : 1).
  - Each block passing `canBreak`: if fuel < 1, ConsumeReagent (message only the first time); if fuel > 0: drop, set air, smoke/explode 1 in 8, fuel -1.
  - Droplist ejects at (i, j, k). Returns false.
- Release (`doRelease`): calls `doBreak`, which is the empty ItemDarkTool base: **release does nothing**.
- Alternate (Extra key): `EEBase.updateHammerMode(player, true)` (toggles the hammer mode, exact rule NOT READ).
- Toggle, passive, held: empty.

## Dark and red matter armour

Dark armour (`ItemDarkArmor.java`, extends ItemArmor `ql`, armour material `cg.e`):
- Max damage 0 (no durability bar, `g(0)`). Texture file `/ee/art/sprites/eqexsheet.png` (inventory sprite sheet).
- Worn texture: helmet, chestplate and boots use `darkmatter_1.png`; greaves use `darkmatter_2.png` (`getArmorTextureFile`).
- Protection (`getProperties`, ISpecialArmor):
  - Helmet (slot 0) vs source `md.i`: ArmorProperties(1, 1.0, 5). Other slot-0 damage: (0, 0.2, 100).
  - Slots 1, 2: (0, 0.3, 150). Slot 3 (boots) uses (0, 0.2, 100), as slot 0 does. Slot order: 0 helmet, 1 chest, 2 legs, 3 boots.
- Armour display value: 4 for slot 0 and 3; 6 for slots 1 and 2.
- Damage to armour: no durability loss (`damageArmor` empty).

Red matter armour (`ItemRedArmor.java`, extends ItemDarkArmor):
- Textures: `redmatter_1.png` (helmet, chest, boots), `redmatter_2.png` (greaves).
- Protection: slot 0 vs `md.i`: (1, 1.0, 10). Slot 0 other: (0, 0.2, 150). Slots 1, 2: (0, 0.3, 225). Slot 3 uses the slot-0-other row (0.2, 150) per the code (`slot != 0 && slot != 3` branch).

Red matter plus armour (`ItemRedArmorPlus.java`, extends ItemRedArmor):
- Textures: `redmatterplus_1.png`, `redmatterplus_2.png`.
- Protection: slot 0 vs `md.i`: (1, 1.0, 15). Slot 0 other: (0, 0.2, 250). Slots 1, 2: (0, 0.3, 375).

Gem armour (abyss helmet, infernal armor, gravity greaves, hurricane boots): NOT READ (no class found by name in the outline; likely in `ItemArcaneRing`/`ItemVolcanite` family or in EEItem; find not yet done).

## Klein stars (`ItemKleinStar.java`)

- Extends ItemEECharged with charge 0 (`super(i, 0)`): no charge bar. Stack size 1. Max damage 1001 (`g(1001)`).
- Points stored as NBT int `points` (`getKleinPoints`, `setKleinPoints`). Max points per tier (`getMaxPoints`, tier from `EEBase.getKleinLevel(stack.c)`):
  - Tier 1: 50000; tier 2: 200000; tier 3: 800000; tier 4: 3200000; tier 5: 12800000; tier 6: 51200000. Other: 0.
- Durability bar (server, inventory tick `a(stack, world, entity, slot, held)` -> `onUpdate`). Damage is inverted: a full bar is damage 0.
  - Points 0: damage set to 0 (bar shows full, as written; this contradicts the formula below).
  - Else, if points <= the tier max: damage = 1001 - points / divisor, divisor = tier max / 1000 (50, 200, 800, 3200, 12800, 51200). So more points, less damage, fuller bar.
  - If points > tier max: damage 1 (bar full).
- Charging, toggle, uncharge: all empty (Klein does not use the charge key or the toggle).
- Extra key (`doAlternate`): message "This Klein Star currently holds N EMC." (N = points).
- Points are EMC. Klein stars are charged by the transmutation/EMC code, which is NOT READ here. `consumeKleinStarPoint(player, 32)` (in items.md fuel) takes 32 points from the first Klein star that has them.
- Sprite: NOT READ (`ItemKleinStar` has no texture override; the sprite is from `EEItem`).
- Stacking, merging, creative items: NOT READ.

## Covalence dust (`ItemCovalenceDust.java`)

- Extends ItemStackable (`ItemStackable` extends ItemModEE). Stackable, `a(true)` (set has subtypes), max damage 0 (`g(0)`).
- Three metas: 0 low, 1 medium, 2 high (creative list: `EEItem.covalenceDust` metas 0, 1, 2).
- Subtype damage: `b(int meta)` returns the icon/item variant index: `bS + meta` for meta < 3 (the base sprite index plus meta), else the base index. Sprite art: NOT READ (texture atlas in `EEItem`/`ItemStackable`).
- Recipes: NOT READ here (recipe file not yet found).

## Hyperkinetic lens (`ItemHyperkineticLens.java`)

- Extends ItemEECharged, max charge 3 (`super(i, 3)`). Max damage: canActivate false, canActivate2 false: (30 + 1) << 0 = 31.
- Field `itemCharging` (public boolean, not used in this class).
- Breaks: right click on a block returns false (no action). Right click on air (`a(stack, world, player)`): sound `ee.sound.wall` (1.0, 1.0); server: `doBreak`. Returns stack.
- Release (`doRelease`): sound `ee.sound.wall`; server: `doBreak`.
- Left click (`doLeftClick`): server: `doBreak`.
- `doBreak` (charge c): cost = 1; +1 if c > 0; +2 if c > 1 (2 extra); +2 if c > 2 (2 extra). Cost values: charge 0: 1; charge 1: 2; charge 2: 4; charge 3: 6. Spawns `EntityHyperkinesis(world, player, c, cost)` in the world.
- Toggle: empty.
- Hyperkinesis entity mechanics (the beam/bolt, `EntityHyperkinesis.java`, 239 lines): NOT READ.
- Cost is passed as `cost` to the entity; EMC/fuel accounting inside the entity: NOT READ.

## Loot ball item (`ee\item\ItemLootBall.java`)

- Extends ItemEECharged with max charge 1. Only the item class is read here; droplist and drop mechanics are in items.md (common base), and the entity (`EntityLootBall.java`, 216 lines): NOT READ.

## Sections still to write (NOT READ yet)

Red matter tools (pickaxe, spade, axe, hoe, hammer, shears, sword, katar, morning star), alchemical bags, divining rods, destruction catalyst, catalytic lens, nova catalyst and cataclysm, mercurial eye, alchemical tome, philosopher's stone mob changes (`EntityPhilosopherEssence`), portable crafting window, repair recipes and the repair charm, gem armour pieces.

## Red matter tools (common)

Base class `ItemRedTool` (`ee\ItemRedTool.java`) for pickaxe, spade, axe, hoe, hammer, shears, katar, mace. `ItemRedSword` extends ItemEECharged.
- Mining speed (2-arg `a(stack, block)`): 18.0 for a block in the tool's list, 2.0 otherwise (the dark base uses 14 and 1).
- Weapon damage: `k + 5` from the constructor (dark is `k + 3`).
- `canActivate()` true for all red tools that do not override it (`ItemRedTool#a()` returns true): max damage = (10*maxCharge + 2) << 1. Max charge 3: 64. Max charge 4 (katar, mace): 84.
- Hit mob: true, no durability (base).
- Toggle key: empty for all red tools.
- Passive, active, held: empty.
- Extra key (`doAlternate`): tool mode cycle `EEBase.updateToolMode` (pickaxe, spade). Sword: `EEBase.updateSwordMode` (sword, katar). Mace: a three-way rule (see mace). Hoe, axe, hammer, shears: empty except the hammer (`updateHammerMode(player, true)`).
- Sounds, particles, drops: as the dark tools (flash 0.8/1.5; smoke and explode 1 in 8; droplist ejects).

### Red matter pickaxe (`ItemRedPickaxe.java`)
- Max charge 3. Weapon damage 6+5 = 11. Max damage 64.
- Mining speed 2-arg: 18 for the list (pb.w, pb.aj, pb.ak, pb.t, pb.Q, pb.ao, pb.H, pb.ai, pb.I, pb.ah, pb.G, pb.aw, pb.ax, pb.aN, pb.aO, pb.aT, pb.bb, pb.N, pb.O, pb.ap), else 2.
- Alternative 3-arg `getStrVsBlock`: pedestal (`EEBlock.eePedestal`) meta 0 or stone (`EEBlock.eeStone`) meta 8 or 9: 1200000. Rock or iron material with charge > 0: 16 + 16*charge. Rock or iron at charge 0: 16. Other: 2-arg value. (Not confirmed as engine-used.)
- Mining hook: same as the dark pickaxe (modes 1 tall, 2 wide, 3 long; free).
- Right click on ore (charge >= 1): vein mine (free, as dark), no swing.
- Release (`doRelease` -> `doBreak`): charge > 0: vein-mine every ore in the 5x5x5 cube around the player, swinging the arm. Free.
- Vein mine (`startSearch`, `doBreakS`): same as dark (bedrock message; 26-neighbour flood fill of the same id; pb.aN and pb.aO count together).
- Canbreak and `a(pb)`: same list as dark.

### Red matter spade (`ItemRedSpade.java`)
- Max charge 3. Weapon damage 5+5 = 10. Max damage 64.
- Mining speed 2-arg: 18 for pb.u, pb.v, pb.bc, pb.E, pb.F, pb.aS, pb.aU, pb.aW, pb.aA; else 2. (`a(pb)` helper: true for pb.aS and pb.aU.)
- Mining hook: same mode impacts as the dark spade.
- Right click on a block: as the dark spade, with the same gravel rule (pb.F vein mine, 1 fuel per block) and the same 2c+1 square shifted by c toward the block for faces 2 to 5, with the same no-decrement fuel loop (as written).
- Canbreak: same as dark spade (list, or materials b, c, o, v, y).
- Release: no override, base empty: nothing.

### Red matter axe (`ItemRedAxe.java`)
- Max charge 3. Weapon damage 12+5 = 17. Max damage 64 (inherits `canActivate` true from ItemRedTool, unlike the dark axe).
- Mining speed 2-arg: material `acn.d` (wood): 18 + 2*charge. Else ItemRedTool (18 list, 2 else).
- Weapon: `a(nn)` inherited: 17.
- Release: no override in the red axe (base empty). Nothing happens on release. (Dark axe does break on release.)
- Air click: sound flash; server: `doBreak`.
- Block click (charge > 0): the tree area, origin at the clicked block (not the player). The same loops as the dark axe, fuel per non-leaf block, ConsumeReagent per the corner rule. Droplist ejects at the origin. Returns false.
- `doBreak` (player origin): same area, centred on the player, origin rounded as double (as the dark axe).
- Toggle: empty.

### Red matter hoe (`ItemRedHoe.java`)
- Max charge 3. Weapon damage 8+5 = 13. Max damage 64.
- Mining speed 2-arg: material `acn.c` or `acn.b`: 18 + 4*charge (divided by 10 if `breakMode`, never set in this class). Else ItemRedTool (18 for pb.v, pb.u; else 2).
- Release, air click, block click, and the crop and tillage rules: identical to the dark hoe, with radius c*c+1 and the same ids. Charge 0 block click: vanilla-like till (see dark hoe).
- Its `a()` canActivate true: 64.

### Red matter hammer (`ItemRedHammer.java`)
- Max charge 3. Weapon damage 14+5 = 19. Max damage 64.
- Mining speed: 2-arg inherited (18 list, 2 else). Alternative 3-arg `getStrVsBlock`: rock material with charge > 0 gives 30; rock at charge 0 gives 14; else the 2-arg value. (Not confirmed as engine-used.)
- Mining hook: if `EEBase.getHammerMode` (NOT READ), `doMegaImpact` at the block, in the look direction. No fuel.
- `doMegaImpact`: same 3x3 plane rule as the dark hammer, free.
- `canBreak`: rock material accepted; else the hammer list. Same as the dark hammer.
- Block click (charge > 0): same face-dependent area as the dark hammer (x, y, z ranges by face l), with ConsumeReagent per block (message once), fuel -1 per block, smoke. Droplist ejects at the clicked block.
- Release: no `doBreak` override, so base (empty): nothing.
- Alternate: `updateHammerMode(player, true)`.

### Red matter shears (`ItemRedShears.java`)
- Max charge 3. Weapon damage 12+5 = 17. Max damage 64.
- Mining speed 2-arg: 15 for pb.bu, pb.K, pb.W; 5 for pb.ab; else ItemRedTool.
- Mining hook: drops the block itself for leaves, pb.bu, pb.W, qk.X, qk.Y (as the dark shears, with `lastMeta`).
- Hit a sheep or mooshroom: `a(nn)` damage 1; hit mob runs `doShear` (not sheared), then `k(1)` (NOT READ).
- `doBreak` (charge c): cube of radius c+2 around the player. Fuel -1 per matched block, ConsumeReagent when fuel < 1. Droplist ejects at the player.
- Block click (charge > 0): same cube at the clicked block; no ConsumeReagent call; fuel goes negative (as written in the dark shears).
- Air click and release: sound flash, server `doBreak`.
- `doShear`:
  - Each shear costs 10 fuel (up to 3 refills per step), as the dark shears.
  - Clone chance: 2 * shears percent (dark is 1*).
  - Sheep wool count: 3 + rand(2) + c/4 (dark is c/8).
  - Mooshroom mushrooms: 5 + rand(2) + c/4 (dark is c/8). Not spawned (same bug as the dark shears: `new fq(...)` never added).
  - Uncharged: sheep 3 + rand(2) wool (spawned); mooshroom: cow + 5 red mushrooms (spawned).
- Toggle, alternate, left click, held: empty.

### Red matter sword (`ItemRedSword.java`)
- Extends ItemEECharged. Max charge 3. Stack size 1. Weapon damage 14 (fixed). Max damage 64 (`a()` true).
- Mining speed 2-arg: 15 for pb.W, else 1.5. `a(pb)`: pb.W only.
- Left click on pb.W: drops the cobweb item (as dark).
- Right click (`a(stack, world, player)`): `player.c(stack, 72000)` always (no client check, unlike the dark sword); use animation `aaq.d` (NOT READ which).
- Release: sound flash; server: `doBreak`.
- `doBreak` (same as the dark sword): pay one level (16 fuel) per charge level; radius R = t/1.5 + 2 where t is the paid levels (t = c+1 when all paid); damage 14 + 2*c to every living entity in the box when `EEBase.getSwordMode(player)` (NOT READ) or the entity is class `yy` (NOT READ).
- Alternate: `EEBase.updateSwordMode(player)` (sword mode toggle; dark sword has no alternate).
- Toggle: empty.

### Red matter katar (`ItemRedKatar.java`)
- Extends ItemRedTool. Max charge 4. Weapon damage 18+5 = 23. Max damage 84 (`a()` true).
- Mining list (2-arg base): pb.x, pb.an, pb.J, pb.au, pb.v, pb.u, pb.K, pb.W, pb.ab.
- Mining speed 3-arg `getStrVsBlock` (the game-facing one if used; NOT CONFIRMED): also stores the block meta as NBT short `lastMeta`. Then: pb.bu, pb.K, pb.W give 15; pb.ab gives 5; material `acn.c` or `acn.b` gives 18 + 4*c; material `acn.d` (wood) gives 18 + 2*c; else the 2-arg base (18 list, 2 else).
- Hit mob (`a(stack, living, living)`): sheep not sheared: `doShear` then `k(1)`; mooshroom: `doShear` then `k(1)`. Returns true.
- `a(nn)`: 1 for sheep or mooshroom, else 23.
- Mining hook: drops the block itself for leaves, pb.bu, pb.W, qk.X, qk.Y (as the dark shears).
- Right click on block (`a(stack, player, world, i, j, k, l)`): client false. Then by the clicked id:
  - Leaf, pb.W, pb.bu, qk.X, qk.Y: `onItemUseShears` (cube of radius c+2 at the clicked block, ConsumeReagent when fuel < 1, fuel -1 per block, droplist, eject at the clicked block; charge 0 does nothing).
  - pb.v or pb.u with air above: `onItemUseHoe` (sound and swing; for charge > 0 the same radius c*c+1 tilling with crop harvest and fuel, as the red hoe; charge 0: vanilla-like till).
  - Wood: `onItemUseAxe` (the tree area with origin at the clicked block, as the red axe).
  - Returns false.
- Air use (`a(stack, world, player)`): client returns stack; server `player.c(stack, 72000)` (use animation `aaq.d`).
- Release (`doRelease`): `doSwordBreak` (sword-like: pay one level per charge, radius t/1.5 + 2, damage 23 + 2*c, sword mode or class `yy`).
- Alternate: `updateSwordMode`.
- Shear rules (`doShear`): clone chance 3 * shears percent (dark 1, red shears 2); sheep wool 3 + rand(2) + c/2; mooshroom 5 + rand(2) + c/2 mushrooms, not spawned (same bug). Uncharged: as the dark shears.
- Toggle: empty.

### Red matter morning star (`ItemRedMace.java`)
- Extends ItemRedTool. Max charge 4. Weapon damage 16+5 = 21. Max damage 84.
- Block list (2-arg base): pb.w, pb.aj, pb.ak, pb.t, pb.Q, pb.ao, pb.H, pb.ai, pb.I, pb.ah, pb.G, pb.aw, pb.ax, pb.aN, pb.aO, pb.aT, pb.bb, pb.N, pb.O, pb.ap, pb.u, pb.v, pb.bc, pb.E, pb.F, pb.aS, pb.aU, pb.aW, pb.aA, and `EEBlock.eeStone`, `EEBlock.eePedestal`, `EEBlock.eeDevice`, `EEBlock.eeChest` (the EE blocks by field; their ids NOT READ here).
- Mining speed 3-arg `getStrVsBlock`: pedestal meta 0 or stone meta 8 or 9: 1200000. Rock or iron material with charge > 0: 16 + 16*c. Rock or iron at charge 0: 16. Other: (2-arg + 4*c). (Not confirmed as engine-used.)
- Mining hook: if the tool mode is not 0, the mode impacts (tall, wide, long; free). Otherwise, if hammer mode on: `doMegaImpact` (free).
- `canBreak`: the list; rock material; materials b, c, o, v, y; else `a(pb)` (true for: pb.ap, pb.ax, pb.aw, pb.ah, pb.G, pb.ai, pb.H, pb.O, pb.N, pb.aN, pb.aO, rock material, pb.aS, pb.aU, iron material). Bedrock never.
- Block click (`a(stack, player, world, i, j, k, l)`): client false. Charge < 1: false. Clears droplist. Then:
  - Ore (`isOre`): `startSearchPick` (vein mine, free, no swing).
  - Rock material (`acn.e`): `onItemUseHammer` (the red hammer area, ConsumeReagent per block, fuel -1 per block).
  - Materials c, b, y, o, v: `onItemUseShovel`. If the block is pb.F with charge >= 1: gravel vein mine (1 fuel per block, recursive). Else the spade square (2c+1), shifted by c toward the block for faces 2 to 5, no fuel decrement (as the spade).
  - Returns true.
- Release (`doRelease`): calls `doBreak`, which this class does not define: base ItemRedTool, empty. **Release does nothing.** `doPickaxeBreak` (5x5x5 vein mine) exists but nothing in the class calls it.
- Extra key (`doAlternate`), three-way rule:
  - Tool mode 0 and hammer mode on: tool mode update (cycle), hammer mode off.
  - Tool mode 0 and hammer mode off: hammer mode on.
  - Tool mode not 0: tool mode update (cycle).
  - (`EEBase.updateToolMode`, `updateHammerMode`: cycles NOT READ.)
- Toggle: empty.

## Alchemical bags (item side)

`ItemAlchemyBag` (`ee\ItemAlchemyBag.java`, extends ItemEECharged with max charge 0):
- 16 variants: `b(meta)` returns `bS + meta` for 0 <= meta < 16 (sprite index). Stack size 1. Sub types on (`a(true)`). Ids: one per colour, `<colour>_alchemical_bag` (colour names and the damage order: NOT READ, from `EEItem`).
- Right click on air (`a(stack, world, player)`): opens GUI `GuiIds.ALCH_BAG` with the bag's damage (`itemStack.i()`) as the id argument, at the player's position, unless the client's `ModLoader.getMinecraftInstance().l()` check (NOT READ) is true. Returns the stack.
- Right click on a block (`a(stack, player, world, i, j, k, l)`): same GUI open. Returns true (no placement).
- Extra key (`doAlternate`): same GUI open (client check as above).
- Charge: none (max charge 0). `doChargeTick`, `doToggle`, `doUncharge`: empty.
- Inventory tick (`a(stack, world, entity, slot, held)`): server only, for a player: key `"bag_" + player.aA + damage` (player name + colour); creates `AlchemyBagData` if missing, then `mapdata.onUpdate(world, player)` (`AlchemyBagData.java`, 694 lines: NOT READ).
- Contents are per player and per colour (not per stack): `getBagData(stack, player, world)` and `getBagData(meta, player, world)` build the same key. `onCreated` (`c(stack, world, player)`) creates the data entry on the server.
- The item does not hold its own contents (no NBT list in the item class). The inventory and the screen are NOT READ (`ContainerAlchChest`, `GuiAlchChest` and `GuiIds.ALCH_BAG` container are not this class).
- What items do inside the bag: NOT READ (`AlchemyBagData`).
- Colour by damage: the 16 sprite indices run from `bS` (base sprite index, NOT READ) plus the damage. The colour names are NOT READ.

## Sections still NOT READ

Alchemical bags' contents (`AlchemyBagData.java`, 694 lines) and screen; divining rods (`ItemDiviningRod.java`, 183 lines); destruction catalyst (`ItemCatalystStone.java`, 354 lines) and nova catalyst and cataclysm (`TileNovaCatalyst`, `TileNovaCataclysm`, `ExplosionNova`, `EntityNovaPrimed`, `EntityCataclysmPrimed`); catalytic lens (`ItemHyperCatalyst.java`, 355 lines, probably; not confirmed); mercurial eye (`ItemMercurialEye.java`, 502 lines); alchemical tome (class not found in the outline; likely `ItemTransTablet` or a `ItemRepairCharm` neighbour, unconfirmed); philosopher's stone mob changes (`EntityPhilosopherEssence.java`, 297 lines) and the portable crafting window (`ContainerPortableCrafting`, `GuiPortableCrafting`); repair recipes and the repair charm (`ItemRepairCharm.java`, 166 lines); gem armour pieces (no class found by name); the hyperkinesis, loot ball and other entities' mechanics; EMC values (`EEMaps`); the 2-arg `a(stack, block)` of ItemEECharged; `EEBase` helpers (`getToolMode`, `updateToolMode`, `getSwordMode`, `getHammerMode`, `direction`, `heading`, `getKleinLevel`).

## Divining rods (`ItemDiviningRod.java`)

- Extends ItemEECharged with max charge 0. Damage values 0, 1, 2 (three tiers, `b(meta)` sprite index `bS + meta` for meta <= 2). Subtype list on.
- Mode (NBT short `mode`): 0 short (multiplier 3), 1 mid (multiplier 16), 2 long (multiplier 64). The multiplier only extends the scan along the clicked face's axis (see `doDivining`); all other axes are +-1.
- Toggle (`doToggle`): only damage > 0 changes the mode. Damage 1: 0 <-> 1. Damage 2: 0 -> 1 -> 2 -> 0. Damage 0: no change. The chat message always shows the current mode: "Divining rod short range (3x3x3)", "mid range (16x3x3)", "long range (64x3x3)".
- Fuel per scan: 2 (mode 0), 4 (mode 1), 8 (mode 2). If fuel is below that, ConsumeReagent twice (message on). Fuel is reduced by the same amount in `doDivining`.
- Right click on a block (`a(stack, player, world, i, j, k, l)`): client false. Cooldown NBT short `cooldown` must be <= 0, else false. Then the scan (`doDivining`, with face `l`). Cooldown is set to 60 / (damage + 1) ticks. Returns true.
- Inventory tick (`a(stack, world, entity, slot, held)`): cooldown -1 per tick while > 0.
- `doDivining`: scans a box around the clicked block where every axis is +-1, except the axis of the clicked face, which reaches -m (face 5, 1, 3 side) or +m (face 4, 0, 2 side) as the code's ranges give (x: -m for face 5, +m for face 4; y: -m for face 1, +m for face 0; z: -m for face 3, +m for face 2). For each block:
  - EMC of the block (`EEMaps.getEMC(id, meta)`) if > 0: counted.
  - Else, if the block drops items (`getBlockDropped` quantity, `quantityDropped`), the EMC of the drop times the quantity: counted.
  - Else, if the block has a smelting result with EMC: the EMC of the product: counted.
  - Tracks the highest, second and third values, the sum `emc`, and the count.
- Chat messages: "Divining suggests a value around... " + floor(sum / count). If damage > 0: " Best found: H" and (tier 2 only) " Second: S Third: T". Note: `msg1 != ""` compares references (as written, so the second line is always sent when damage > 0).
- Sprite: the damage value (0, 1, 2) selects the sprite. Sounds: none in this class.
- Charge: none (max charge 0): `doChargeTick` and `doUncharge` empty. Stack size: default.
- Left click, air click, release, alternate: not overridden (base empty).

## Repair charm (`ItemRepairCharm.java`)

- Extends ItemModEE (not ItemEECharged). Stack size 1.
- Passive: inventory tick (`a(stack, world, entity, slot, held)`): if the entity is a player, `doRepair(player, world)` every tick.
- `doRepair`: for the player's main inventory (`ap.a`) then the second array (`ap.b`, the armour slots as the code reads them), each non-empty stack: looks up the item in `repairItemArray` (49 entries). If the stack's item matches index j and the stack's damage `i()` >= `covalenceValueArray[j]`, and `EEBase.Consume` takes one covalence dust of type `getCovalenceType(j)` from the player (`Consume(stack, player, false)`), then the stack's damage is reduced by `covalenceValueArray[j]` (repairs by that many durability points). One repair per stack per tick (the loop breaks after the first success).
- Covalence type (`getCovalenceType(i)`): 0 low, 1 medium, 2 high. Rule: 0 for i 0-9, 25-28, 46; 1 for i 10-19, 29-40, 45, 47; 2 for i 20-24, 41-44; otherwise 0.
- The table (index, item from letters.json, repair cost in durability, covalence dust needed):

| index | item (today's id) | cost | dust |
|---|---|---|---|
| 0 | minecraft:wooden_pickaxe | 20 | low |
| 1 | minecraft:wooden_shovel | 50 | low |
| 2 | minecraft:wooden_sword | 30 | low |
| 3 | minecraft:wooden_axe | 20 | low |
| 4 | minecraft:wooden_hoe | 30 | low |
| 5 | minecraft:stone_pickaxe | 44 | low |
| 6 | minecraft:stone_shovel | 120 | low |
| 7 | minecraft:stone_sword | 65 | low |
| 8 | minecraft:stone_axe | 44 | low |
| 9 | minecraft:stone_hoe | 65 | low |
| 10 | minecraft:iron_pickaxe | 85 | medium |
| 11 | minecraft:iron_shovel | 250 | medium |
| 12 | minecraft:iron_sword | 125 | medium |
| 13 | minecraft:iron_axe | 85 | medium |
| 14 | minecraft:iron_hoe | 125 | medium |
| 15 | minecraft:golden_pickaxe | 10 | medium |
| 16 | minecraft:golden_shovel | 25 | medium |
| 17 | minecraft:golden_sword | 15 | medium |
| 18 | minecraft:golden_axe | 10 | medium |
| 19 | minecraft:golden_hoe | 15 | medium |
| 20 | minecraft:diamond_pickaxe | 520 | low |
| 21 | minecraft:diamond_shovel | 1550 | low |
| 22 | minecraft:diamond_sword | 785 | low |
| 23 | minecraft:diamond_axe | 520 | low |
| 24 | minecraft:diamond_hoe | 785 | low |
| 25 | minecraft:leather_helmet | 8 | low |
| 26 | minecraft:leather_chestplate | 6 | low |
| 27 | minecraft:leather_leggings | 7 | low |
| 28 | minecraft:leather_boots | 7 | low |
| 29 | minecraft:iron_helmet | 31 | medium |
| 30 | minecraft:iron_chestplate | 24 | medium |
| 31 | minecraft:iron_leggings | 26 | medium |
| 32 | minecraft:iron_boots | 33 | medium |
| 33 | minecraft:chainmail_helmet | 16 | medium |
| 34 | minecraft:chainmail_chestplate | 12 | medium |
| 35 | minecraft:chainmail_leggings | 13 | medium |
| 36 | minecraft:chainmail_boots | 16 | medium |
| 37 | minecraft:golden_helmet | 16 | medium |
| 38 | minecraft:golden_chestplate | 12 | medium |
| 39 | minecraft:golden_leggings | 13 | medium |
| 40 | minecraft:golden_boots | 16 | medium |
| 41 | minecraft:diamond_helmet | 78 | low |
| 42 | minecraft:diamond_chestplate | 46 | low |
| 43 | minecraft:diamond_leggings | 52 | low |
| 44 | minecraft:diamond_boots | 64 | low |
| 45 | minecraft:flint_and_steel | 60 | medium |
| 46 | minecraft:fishing_rod | 60 | low |
| 47 | minecraft:shears | 235 | medium |
| 48 | minecraft:bow | 128 | high |

- Note: cost is in damage points; each repair uses one covalence dust of the listed type. The `ConsumeMaterial` path is `EEBase.Consume` (items.md).
- Charm sprite and recipe: NOT READ (the recipe is in the recipe files, not this class).
- Repair charm `repairItemArray` values are filled in the static block, so the table above is complete for the 49 indices.
