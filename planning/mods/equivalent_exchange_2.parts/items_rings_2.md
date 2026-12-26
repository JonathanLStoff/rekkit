# Equivalent Rust 2 (1.2.5): rings, stones, projectiles, part 2

Source: `assets/decompiled/EE2ClientV1.4.6.5`. Base rules (charge, toggle, keys, fuel, duration timer) are in `items.md` and `items_rings.md`; this file only adds what each item does. Each group ends with `Class#method`.

Letters used (`letters.json`): `pb.az` wheat block, `pb.aX` sugar cane block, `pb.aV` cactus, `pb.u` grass block, `pb.v` dirt, `pb.E` sand, `pb.w` cobblestone, `pb.y` oak sapling, `pb.ar` fire, `pb.ap` obsidian, `pb.aS` snow layer, `pb.aT` ice, `pb.M` glass, `pb.A` water, `pb.C` lava, `pb.J` oak log, `pb.K` oak leaves, `pb.x` oak planks, `pb.bd` glowstone block, `qk.ad` dandelion, `qk.ae` poppy, `qk.af` brown mushroom, `qk.ag` red mushroom. Items: `yr.S` wheat seeds, `yr.aJ` sugar cane, `yr.aW` ink sac (bone meal at damage 15), `yr.l` arrow, `yr.aC` redstone, `yr.m` coal (damage 1 = charcoal), `yr.M` gunpowder, `yr.aT` glowstone dust, `yr.n` diamond, `yr.o` iron ingot, `yr.p` gold ingot.

Not in `letters.json`: `qk.X` (the grass plant placed on grass at 1/4000 per tick; the code sets its meta to 1). `acn.g` = water material, `acn.h` = lava material (inferred from every use; the table has no entry for materials).

Block ids used directly: 8 flowing water, 10 flowing lava, 11 still lava, 12 sand, 49 obsidian, 4 cobblestone, 60 farmland, 78 snow layer.

Ring timers (from `items_rings.md`): a timer item is free when its `ConsumeReagent` refills it (`updatePlayerEffect`), and it is paid when it uses `ConsumeReagentForDuration` (duration fuel table in `items_rings.md`). "Refill 200" below means the timer is set to 200 with no cost whenever it reaches 0, so the item stays on until toggled off.

Fuel for heals (`burnFuel`, shared by the four stones): needs 4 fuel points. If the stack has fewer than 4, the base `ConsumeReagent` adds fuel from items (values in `items.md`: 32 Klein points = 4, aeternalis fuel 1024, mobius fuel 256, glowstone block 192, alchemical coal 64, glowstone dust 48, gunpowder 24, coal damage 0 16, redstone 8, charcoal 4), then 4 more are taken. If still short, no heal. So one burn = 4 fuel points, and fuel is added one item at a time, never by the burn itself.

Health units: "half-hearts" = health points (20 = 10 hearts). `player.k(n)` is taken as heal n points (identity assumed).

---

## Harvest Goddess Band (`ee\ItemHarvestRing.java`, 502 lines)

- Id `equivalent_rust_2:harvest_goddess_band`. Class `ItemHarvestRing`, `super(i, 0)`: no charge, no bar, no charge ticks (`doChargeTick`, `doUncharge` empty). `canActivate` true (bit 1).
- Icon: off `bS`, on `bS+1` (`b(int)`).
- Mining speed: `a(stack, block)` returns 0 for every block (no digging bonus).
- Timer: duration fuel (`ConsumeReagent` = `ConsumeReagentForDuration`). Costs the duration table once per timer expiry while on.
- Toggle: base (bit 1, damage +-1, sound `ee.sound.break`/`heal` 0.8, pitch 1/(rand*0.4+0.8)).
- Extra key, left click (`doLeftClick` = fertilize), release: see below. Release does nothing (base empty).
- NBT `tempMeta`: sapling type last chosen (0 oak, 1 spruce, 2 birch).
- Costs everywhere: items only (seeds, cactus, sugar cane, saplings, bone meal). No EMC.

### Right click on a block (`a(stack, player, world, x, y, z, side)`, server only; client returns false). First match wins
1. Clicked block is farmland (id 60): for x and z offsets -5..5 at the clicked y: each farmland with air above, while 1 wheat seeds (`yr.S`) can be taken, becomes wheat (`pb.az`) above. Smoke 1 in 8. Returns true. One seed per planted cell. Area 11 x 11.
2. Clicked block is sand (id 12): the origin moves 5 blocks by aim (`EEBase#direction`: aim 5 (+X) x+5; aim 4 (-Z) z-5; aim 3 (-X) x-5; aim 2 (+Z) z+5; up or down: no move). Then offsets -5..5: sand with air above, where both offsets are multiples of 5, and 1 cactus (`pb.aV`) can be taken, becomes cactus above. Smoke 1 in 8. Returns true.
3. Clicked block is not dirt (`pb.v`), grass (`pb.u`) or `qk.X`: returns false (vanilla use, nothing here).
   - If the clicked block is `qk.X`: it drops 1 item and is removed; the origin moves down 1 (the planting is on the dirt under it).
   - Reed mode if any side neighbour of the origin (x+-1 or z+-1) is water (`acn.g`): offsets -8..8 at the origin's height: dirt or grass with air above and a water side neighbour, and 1 sugar cane (`yr.aJ`) can be taken, becomes sugar cane (`pb.aX`) above.
   - Else sapling mode: offsets -8..8 where both offsets are multiples of 4: dirt or grass with air above (or `qk.X`, removed first), and a sapling can be taken. Takes oak sapling (meta 0) if it has one, else spruce (meta 1), else birch (meta 2); the chosen meta is stored in `tempMeta` and the sapling is placed above with that meta. Smoke 1 in 8.
   - Returns true whenever the block was dirt, grass or `qk.X`.
   Area for reeds and saplings: 17 x 17 at one height. Range: 8 blocks.
   `Harvest#a(block use)`

### Left click (`doLeftClick` = `doFertilize`)
- Sound `ee.sound.flash` (0.7, pitch 1.0) at the player on both sides, at the start.
- Server only growth. Area: cube -15..15 around the player (31 x 31 x 31).
- Cost: the first growth in the click takes 4 bone meal (`yr.aW` at damage 15, `ConsumeReagentBonemeal`). The first failed try shows the out-of-reagents message. Every later growth in the same click is free.
- Growth rules, inside the -3..3 cube (7 x 7 x 7) unless said otherwise:
  - Wheat (`pb.az`) with meta < 7: meta +1. Smoke 1 in 8.
  - Sugar cane (`pb.aX`): if the block 4 below is not sugar cane and the block above is air, cane is placed above. Cactus (`pb.aV`): same rule with cactus.
  - Dandelion, poppy, mushrooms (`qk.ad`..`qk.ag`): one copy to the west (x-1) if that cell is air; else one copy to the north (z-1) if that is air.
  - Saplings (`pb.y`) anywhere in the -15..15 cube (no -3..3 limit): each has a 25% roll per click (random 0..99 below 25). On a hit the sapling is removed and a tree is generated: meta 1 uses generator `rb`, meta 2 uses `i`, other metas use `sb`, and 1 in 10 of those uses `zz`. If generation fails, the sapling is put back with its meta. Smoke 1 in 8. Generator identities: NOT CONFIRMED.
- Sound `ee.sound.flash` (0.7, 1.0) again on the first growth.
   `Harvest#doFertilize`

### Passive (`doPassive`, every tick in the hotbar, active or not; cube -5..5 around the player)
- Wheat with meta < 7: 1 in 600 per tick, meta +1.
- Dirt with air above: 1 in 800 per tick, becomes grass (`pb.u`).
- Grass with air above: 1 in 4000 per tick, `qk.X` placed above with meta 1.
- Sugar cane or cactus with air above, and no cane or cactus 4 blocks below: 1 in 600 per tick, copies itself above. Smoke 1 in 8.
- Dandelion, poppy, mushrooms: each cell 1 in 2 per tick, then: if the cell to the west is not air or the ground under it is not grass: 1 in 1800 copy to the north (z-1) if that cell is air over grass; otherwise 1 in 800 copy to the west (x-1). Smoke 1 in 8 on each copy.
   `Harvest#doPassive`

### Active (`doActive`, only while bit 1 is on and the timer runs; cube -5..5)
- Ripe wheat (meta >= 7): drops its items (0.05 chance, then a 1.0 drop call) and is removed. Smoke 1 in 8.
- Unripe wheat (meta < 7): 1 in 400 per tick, meta +1.
- Sugar cane or cactus with the same plant 4 below: the block 3 below (cane) or 4 below (cactus) is dropped (0.25, then 1.0) and removed. Smoke 1 in 8.
- Dandelion, poppy, mushrooms, `qk.X`: dropped (0.05, then 1.0) and removed. Smoke 1 in 8.
- Every other block: untouched.
   `Harvest#doActive`

### Other keys and effects
- Release: base (empty). Extra: base (empty). Held: base.
- Sprite: `bS` off, `bS+1` on.
- Sounds: fertilize flash (0.7, 1.0); toggle break/heal (0.8).
- Risk: untested in game.

---

## Gem of Eternal Density (`ee\ItemEternalDensity.java`, 246 lines)

- Id `equivalent_rust_2:gem_of_eternal_density`. `super(i, 0)` (no charge, no bar), stack size 1. `canActivate` true (bit 1).
- Icon: off `bS`, on `bS+1`.
- Timer: refill 200 with no cost (`ConsumeReagent` = `updatePlayerEffect(200)`). It stays on until toggled off.
- Stored EMC: NBT int `emc`. Target: NBT `targetID` / `targetMeta`.
- Toggle: base (bit 1, damage +-1, sounds 0.8).
- Right click, release, left click, extra: no overrides (base, empty). The gem has no air action and no block action.
- Passive (`doPassive`, every tick in the hotbar):
  - If the gem is NOT active: `dumpContents` (below).
- Active (`doActive`, every tick while on): `doCondense` (below).
- `dumpContents` (each tick, while the item is off): in this order, each repeated while stored EMC >= the item's EMC and there is room in the inventory: red matter (`EEItem.redMatter`), dark matter (`EEItem.darkMatter`), diamond (`yr.n`), gold ingot (`yr.p`), iron ingot (`yr.o`), cobblestone (`pb.w`). Each pays its EMC from the store and is pushed into the inventory. `Gem#dumpContents`
- `doCondense` (server only, active):
  1. If a product exists for the current target, the store is at least the product's EMC and there is room: push the product and pay its EMC.
  2. Target choice: the highest-EMC valid material in the inventory (ties go to the later slot), stored in `targetID` / `targetMeta`.
  3. If a target exists and one of it can be taken (1 item): store += the target's EMC.
  This eats 1 inventory item per tick at most. `Gem#doCondense`
- `product` by the target's EMC tier: below iron ingot -> iron ingot; below gold ingot -> gold ingot; below diamond -> diamond; below dark matter -> dark matter; below red matter -> red matter; else none.
- `isValidMaterial`: EMC must be non-zero; cobblestone is refused when the inventory holds 64 or fewer; an item id beyond the block list is allowed only for iron, gold, diamond, dark matter (red matter is refused); fuel items (`EEMaps.isFuel`) are refused; oak log and oak planks are refused; blocks with a tile entity are refused; otherwise `EEMaps.isValidEDItem`.
- Costs: EMC is stored, not spent. Only items are consumed (1 per tick at most).
- Sounds: toggle only. Sprite changes: icon only.

---

## Void Ring, lines 200-458 (`ee\ItemVoidRing.java`, 458 lines; lines 1-200 are in `items_rings.md`)

- Maxcharge 0 (no bar). `canActivate` true. Icon: damage 0 `bS`, damage 1 `bS+1`.
- Void is NOT in the duration list: its `doActive` is empty and it never takes fuel.
- Passive (`doPassive`, every tick in the hotbar):
  - If active: `doAttraction`, then `doCondense`.
  - If not active: `dumpContents` (same list and rules as the Gem, above).
   `Void#doPassive`
- `doAttraction` (server only): for every item entity (class `fq`), every `EntityLootBall` (exact class) and every entity of class `bz` (identity NOT READ) inside the box +-10 around the player: `PullItems`.
- `PullItems` for item entities (exact class `fq`):
  - Offset d = player centre (x + 0.5) minus the item's centre, per axis. d4 = (dist^2)^2.
  - If d4 <= 6^4 (dist <= 6 blocks): per axis, value = d * 0.02 / d4 * 216, clamped to +-0.1, then added to the item's motion times 1.2. The item moves toward the player.
  - `EntityLootBall` (exact class): the same branch, same numbers.
  - Class `bz`: branch NOT READ (`PullItems` lines 60+ in `ItemVoidRing.java`).
   `Void#PullItems`
- `doCondense` and `product`, `target`, `isValidMaterial`, `dumpContents`: same as the Gem (see above), run each tick while active.
- `doToggle` (overridden, not base): if on: damage 0, NBT `active` false, sound `ee.sound.break` (0.8, pitch 1/(rand*0.4+0.8)). If off: damage 1, `active` true, sound `ee.sound.heal`. No cost.
- `doChargeTick` and `doUncharge`: empty. `canActivate` true.
- Sounds: toggle only.
- Passive on the item: active = attraction (pull within 6 blocks, 10-block box) plus one item consumed per tick.

---

## Watch of Flowing Time (`ee\ItemWatchOfTime.java`, 92 lines)

- Id `equivalent_rust_2:watch_of_flowing_time`. `super(i, 4)`: maxCharge 4. `canActivate` true (bit 1).
- Icon: off `bS`, on `bS+1`.
- Timer: duration fuel (`ConsumeReagent` = `ConsumeReagentForDuration`). Paid per timer expiry while on.
- Extra key (`doAlternate`): `EEBase.updateWatchCycle(player)`, which advances the player's watch cycle (values 0, 1, 2 are used). Cycle function: NOT READ.
- Toggle: base.
- Right click, release, left click, held, active: empty.
- Passive (`doPassive`, every tick in the hotbar, whether on or off):
  1. Time: if the player's cycle == 1, world time += 2 * charge each tick (fast forward). If the cycle == 2, world time -= 2 * charge each tick (rewind).
  2. Slow: every entity within the box +-10 around the player (the player is excluded) gets `slowEntities(entity, charge + 1)`, except: item entities (`fq`), `bz`, `EntityGrimArrow`, `EntityPhilosopherEssence`, `EntityLavaEssence`, `EntityWaterEssence`, `EntityWindEssence`, `EntityHyperkinesis`, `EntityPyrokinesis`.
     - Only the x and z motion are changed; y is unchanged.
     - i = charge + 1. If i < 4: x and z motion divided by i*(i+1): charge 0 /2, charge 1 /6, charge 2 /12. If i >= 4: divided by (i^4 + 1): charge 3 /257, charge 4 /626.
  3. Two watches: if this watch is on and another watch in the 9 hotbar slots is also on, `doToggle` is called with this item's stack (the one being ticked), not the other watch's. As written, the ticking watch is toggled; probably a bug.
   `Watch#doPassive`, `Watch#slowEntities`
- Costs: fuel timer only. No EMC.
- Sounds: toggle base (0.8).
- Sprite: on `bS+1`, off `bS`.

---

## Soul Stone (`ee\ItemSoulStone.java`, 109 lines)

- Id `equivalent_rust_2:soul_stone`. `super(i, 0)`: no charge, no bar. `weaponDamage` = -2 (the field is set; the melee code that reads it is NOT READ). `canActivate` true.
- Icon: off `bS`, on `bS+1`.
- Timer: refill 200 free (`ConsumeReagent` overridden).
- Right click in air (`a(stack, world, player)`): sound `ee.sound.heal` (0.8, pitch 1/(rand*0.4+0.8)) on both sides, even if no heal happens. Server: `doHeal(2)`.
- Release (`doRelease`): same sound, server `doHeal(2)`.
- `doHeal(n)`: if health < 20 and `burnFuel` succeeds: heal n points.
  - Right click or release: 2 points (1 heart) for 4 fuel.
- Active (`doActive`): if health < 20, count +1 per tick. Every 10th count: `doHeal(1)`: 1 point (half a heart) for 4 fuel. No sound while active.
- Toggle: base. Extra, left click, passive, held: empty.
- Costs: 4 fuel per heal call. A right click (2 points) costs 4 fuel, so 2 fuel per half-heart; an active tick-heal (1 point) also costs 4 fuel, so 4 fuel per half-heart.
- Sprite: off `bS`, on `bS+1`.
- Sounds: heal on right click and release; toggle break/heal.

---

## Life Stone (`ee\ItemLifeStone.java`, 120 lines)

- Id `equivalent_rust_2:life_stone`. `super(i, 0)`, `weaponDamage` -2 (as above), `canActivate` true. Timer refill 200 free. Icon `bS`/`bS+1`.
- `doHeal(n)`: two independent parts.
  1. Food: if food < 19 and `burnFuel` succeeds: food +1 (saturation 1.0). No sound.
  2. Health: if health < 20 and `burnFuel` succeeds: heal n points, sound `ee.sound.heal` (0.8, pitch formula).
  Each part burns 4 fuel.
- Right click (`a`): sound heal (0.8) on both sides. Server: `doHeal(2)`: up to +1 food and up to +2 health, 4 fuel each (up to 8 fuel).
- Release (`doRelease`): same sound, server `doHeal(2)`: same result.
- Active (`doActive`): `tickCount` +1 per tick, reset to 1 when it passes 100.
  - If food < 19 and tickCount % 10 == 0: `doHeal(1)`.
  - If health < 20 and tickCount % 10 == 0: `doHeal(1)` again.
  Each `doHeal` checks both parts, so at one 10-tick mark up to 2 food and 2 health (4 burns, 16 fuel) can happen.
- Toggle: base. Extra, left click, passive, held: empty.
- Sounds: heal on right click, release and each health heal; toggle break/heal.

---

## Mind Stone (`ee\ItemMindStone.java`, 86 lines)

- Id `equivalent_rust_2:mind_stone`. `super(i, 0)`, `weaponDamage` 1, `canActivate` true. Timer refill 200 free. Icon `bS`/`bS+1`.
- Stored XP: NBT long `experience`.
- Right click in air (`a`): no sound, no swing, no cooldown, no cost. Client returns. Server: `playerTakeLevel(1)`:
  - While stored XP > 0 and no level was gained yet: stored -1, player progress +1/xpCap (xpCap = `player.aE()`, XP needed for the next level). If progress reaches 1: progress -1, level +1, stop.
  - So one click gives at most one level and stops when the store is empty.
- Active (`doActive`, every tick while on, free): `stoneTakeXP`:
  - If the player has a level (`aU > 0`) and progress < 1/xpCap: call `player.j(1)` (1.2.5 method, identity NOT CONFIRMED) and stored += xpCap.
  - Else: progress -= 1/xpCap (no floor: can go below 0) and stored += 1.
  So each tick the stone takes about one XP point from the player, or a whole level's XP when the player has a level and little progress.
- Toggle: base. Extra, left click, passive, held: empty.
- Sounds: toggle only. The mind stone plays no sound of its own.

---

## Body Stone (`ee\ItemBodyStone.java`, 110 lines)

- Id `equivalent_rust_2:body_stone`. `super(i, 0)`, `weaponDamage` 1, `canActivate` true. Timer refill 200 free. Icon `bS`/`bS+1`.
- Feeds food only, never health. `doHeal(n)`: if food < 19 and `burnFuel` succeeds: food +1 (saturation 1.0). The n argument is not used.
- Right click (`a`): sound heal (0.8, pitch formula) on both sides. Server: `doHeal`: +1 food for 4 fuel.
- Release (`doRelease`): same sound, same +1 food for 4 fuel.
- Active (`doActive`): while food < 19, count +1 per tick; every 10th count: `doHeal`: +1 food for 4 fuel. So while hungry, one food point per 10 ticks at 4 fuel each (0.4 fuel per tick). Food >= 19: nothing is counted, nothing is burnt.
- Toggle: base. Extra, left click, passive, held: empty.
- Sounds: heal on right click and release; toggle break/heal.

---

## Ring of Arcana (`ee\ItemArcaneRing.java`, 973 lines)

- Id `equivalent_rust_2:ring_of_arcana`. `super(i, 0)`: maxCharge 0, so the charge never rises and every "charge" effect runs at charge 0. `canActivate` true (bit 1). Timer: duration fuel (`ConsumeReagent` = `ConsumeReagentForDuration`), in the duration list; the timer runs in every mode while on.
- Modes: NBT string `mode`, default ice. The damage value is the icon and the state: ice 0, fire 2, wind 4, earth 6, plus 1 when on. `b(int)` returns `bS + damage` for damage <= 7.
- Inventory tick (`a(stack, world, entity, slot, held)`, server only): the first time a ring is seen (`init` flag not set), it advances one mode (ice -> fire, damage +2) and sets `init`. As written, a new ring starts in fire mode. Then the icon is updated.
- Extra key (`doAlternate`): advance the mode: ice -> fire -> wind -> earth -> ice. Damage +2 each step (earth -> ice: -6). No sound, no cost.
- Toggle (`doToggle`, overridden): on -> off: if the bit is set, damage -1; NBT `active` false; sound `ee.sound.break` (0.8, pitch formula). Off -> on: damage +1 if the bit is clear; `active` true; sound `ee.sound.heal`. Then the icon is updated.
- Left click: empty.
- Passive (`doPassive`, every tick in the hotbar, on or off):
  1. Fall distance: `player.M` set to 0 if >= 0. No fall damage from any height, in any mode.
  2. Thunder cooldown -1 per tick (NBT short `thunderCooldown`, floor 0).
  3. If on:
     - Wind: if the timer <= 0, `ConsumeReagent` (fuel). If the timer > 0: `doInterdiction`, then the timer -1 more (on top of `mod_EE`'s own -1, so wind burns the timer at 2 per tick). If the timer is still <= 0: `doToggle` (off).
     - Ice: `doFreezeOverTime`.
     - Fire: `doBurnOverTime`.
  4. Earth mode, on or off: `doPassiveHarvest`.
- Active (`doActive`, when on and the timer runs): earth -> `doActiveHarvest`. Other modes: nothing.
- Right click on a block (server only): the same as the Harvest band's block click (seeds on farmland, cactus on sand, sugar cane or sapling on dirt or grass). NOT gated by mode: works in every mode. Sapling type in NBT `tempMeta`. No sound, no swing.
- Right click in air (`a(stack, world, player)`), by mode:
  - Ice: `doSnowball`: swing; sound `random.bow` (0.5, pitch 0.4/(rand*0.4+0.8)); server spawns the ice projectile `uq` (NOT READ).
  - Fire: `doFireball`: swing; sound `ee.sound.wall` (1.0, 1.0); server spawns `EntityPyrokinesis`.
  - Wind: `doGale`: sound `ee.sound.gust` (0.6, 1.0); server spawns `EntityWindEssence`.
  - Earth: nothing.
  No cost at spawn in any mode.
- Release (`doRelease`), by mode: wind -> `doThunder`; ice -> `doFreeze`; fire -> `doFireWall`; earth -> `doFertilize`.

### Ice mode (copies the Zero Ring's release and active; same effects, fixed size)
- Release = `doFreeze`: sound `ee.sound.wall` (1.0, 1.0) on both sides. Server: area x and z -1..1 around the player, y from player -2 to +1 (3 x 3 x 4), fixed (the charge is always 0). Same three effects as the Zero Ring's release: snow layer (`pb.aS`) on air above a solid block; ice (`pb.aT`) on water with air above; obsidian (`pb.ap`) on a lava source (meta 0) with air above. No cost.
- Active = `doFreezeOverTime`: same as the Zero Ring's active: living entities in the box +-5 with x or z motion > 0 get x and z motion *0.2. Cube -4..4 with the Zero Ring's skip rule: 1 in 20 snow on a solid block; 1 in 3 ice on water with air above; 1 in 3 obsidian on a lava source with air above.
- Air right click: projectile `uq` (NOT READ).

### Fire mode (copies the Ignition Ring's fire wall and burn; wall width is fixed)
- Release = `doFireWall`: sound `ee.sound.wall` (1.0, 1.0). Server: yaw from the player, origin = player block. Loop depth -1..1, height -2..1, width -30..30 (61 wide; tempCharge is fixed at 10, not the ring's charge). Target cells: air or snow (78) with a non-air block below -> fire (`pb.ar`). The yaw mapping is the same as the Ignition Ring's. Size 3 x 4 x 61. No cost.
- Active = `doBurnOverTime`: living entities in +-5: each tick 1 in 30 takes 5 fire damage and is set on fire for 60 (`EEProxy.dealFireDamage`, `e(60)`). Cube -4..4 with the skip rule, 1 in 120 per cell per tick: air with a non-air block below -> fire; else if the cell, or a neighbour at +-1 along x, then y, then z, is oak leaves (`pb.K`) or oak log (`pb.J`) -> the cell becomes fire.
- Fire mode has NO passive fire removal (that is earth mode only).
- Air right click: `EntityPyrokinesis` (see projectiles), sound wall (1.0, 1.0).

### Wind mode (copies the Swiftwolf's bit-2 push, and adds thunder)
- Release = `doThunder`: for each living entity (class `yy`) in +-5: if `thunderCooldown` <= 0 and the entity's cell is open to the sky (`player.k.m(x,y,z)`, identity assumed) and a 1 in 1 check passes: strike lightning (`world.e(new d(...))`) on it and set `thunderCooldown` to 20. No random roll. The cooldown is per ring, so at most one bolt per 20 ticks, and only the first qualifying entity in each call.
- Air right click: `doGale` (see above), `EntityWindEssence`.
- Active = `doInterdiction`, in passive, each tick (timer-costed; 2 per tick as above): entities of classes `yy`, `nm`, `bt` in +-5 (players skipped):
  - 1 in 1200 per tick per entity: lightning on its cell if the cell is open to the sky.
  - The push (same formula as the Swiftwolf's bit 2): offset d = player centre minus entity centre; d4 = (dist^2)^2; only if d4 <= 6^4 (dist <= 6). Per axis value = -(d * 0.02 / d4) * 216. x and z: >0 -> +0.12, <0 -> -0.12. y: > 0.2 or < -0.1 -> +0.12; else unchanged. Added to the entity's motion.
  - After the loop: if the world is not thundering: set thundering on, thunder time 300. This happens every tick while wind is on and the storm is off.

### Earth mode (copies the Harvest Goddess Band; smoke differs)
- Release = `doFertilize`: same as the Harvest band's left click (sound, cube -15..15, 4 bone meal per click, same growth rules), with one difference: wheat growth and sapling growth always make smoke (the Harvest band smokes 1 in 8). Cane, cactus and flower copies do not smoke.
- Right click on a block: same as the Harvest band's block click, in any mode (see above).
- Passive (`doPassiveHarvest`, every tick, earth mode, on or off): first, the 3 x 3 cells one below the feet: fire -> air (no sound). Then the Harvest band's passive (wheat 1/600, dirt 1/800 to grass, grass 1/4000 to `qk.X`, cane and cactus copies 1/600, flower spread 1/2 then 1/1800 or 1/800), with smoke every time for cane and flower copies (the Harvest band smokes 1 in 8).
- Active (`doActiveHarvest`, earth on and timer running): same as the Harvest band's active, with smoke every time a block is harvested (Harvest band: 1 in 8).

### Costs and sounds, all modes
- Costs: duration fuel per timer expiry while on; 4 bone meal per release fertilize; items per planted block; no EMC. Wind mode burns the timer at 2 per tick.
- Sounds: gust (wind air), wall (fire air, freeze release, fire wall), random.bow (ice air), flash (fertilize), toggle break/heal (0.8).
- Sprite: icon = mode (ice 0, fire 2, wind 4, earth 6) plus 1 when on.

---

## Projectiles

### `EntityWaterEssence` (`ee\EntityWaterEssence.java`, 237 lines; lines 1-120 from the earlier pass, 121-237 read now)
- Spawned by the Evertide Amulet's release. No cost at spawn. Flies along the look vector at speed 1.991. Lines 1-120 (from the earlier pass): when landed, it is removed on the next tick if the block under it is unchanged; otherwise it moves on at 0-20% of its velocity. In water: 4 smoke particles per tick, sound `random.fizz` (1.0, pitch 1.2/(rand*0.2+0.9)), removed.
- Sky (lines 130-139): when y > 256 and moving up: if not raining, raining on with rain time 600; else rain time +600. Removed. No cost.
- Lava around it (lines 141-159): the 3 x 3 x 3 cells around its cell: lava source (`acn.h`, meta 0) -> obsidian (49), smoke; flowing lava (meta <= 4) -> cobblestone (4), smoke.
- Hits (after 3 ticks in the air, lines 161-203): nearest living entity, not the local player (`ModLoader` check), or the block raytrace.
  - Entity hit: makeWater at the entity's cell.
  - Block hit: no separate step (the common step below handles it).
  - Then, always: makeWater at the projectile's current cell (the entity's cell if one was hit). Then removed.
- `makeWater(x, y, z)` (lines 214-226): air -> flowing water (8); still lava (11) -> obsidian (49); flowing lava (10) with meta <= 14 -> cobblestone (4); flowing lava with meta > 14 -> obsidian (49); any other block: unchanged.
- Sounds: fizz in water. Costs: none.

### `EntityLavaEssence` (`ee\EntityLavaEssence.java`, 269 lines; read 1-240 and 240-269)
- Spawned by the Volcanite Amulet's release with `chargeMax` = charge >= 8 (never true at max charge 4). Speed 0.991. `grab` = true: the ray trace hits liquids. No gravity term in the code read.
- Each tick: every water cell (`acn.g`) in the 5 x 5 x 5 box becomes air. Each: smoke with motion (0, 0.1, 0) and fizz (1.0, pitch 1.2/(rand*0.2+0.9)).
- Sky (y > 256 and moving up): Klein 1 point -> clear the rain (off, rain time 0) and the thunder (off, time 0), removed. Else redstone 1 -> the same, removed. Else removed. Costs 1 Klein point or 1 redstone.
- In water: 4 smoke. Its own cell's water becomes air.
- Hits (after 3 ticks): nearest living entity (not the player) or the block raytrace.
  - Entity hit: Klein 2 points -> if not fire-immune: damage 12 (fire source), set on fire 600 ticks; removed. Else redstone 2 -> the same. Else (no fuel): if not fire-immune: damage 1, set on fire 10 ticks. Removed. Costs 2 Klein points or 2 redstone when it hits with fuel.
  - Block hit: `makeLava` at the projectile's current cell (`EntityLavaEssence#makeLava`, server only): Klein 64 points -> if the cell is air, flowing lava (10). Else redstone 1 -> if air, lava. Else 2 coal with damage equal to the cell's x coordinate (`Consume` matches damage = x; looks like a bug, probably meant 0 or 1; flagged) -> if air, lava. Removed.
- Sounds: fizz in water only when `chargeMax` (never at max 4); the water-removal fizz in the 5 x 5 x 5 loop is always on.

### `EntityWindEssence` (`ee\EntityWindEssence.java`, 275 lines; all read)
- Spawned by the wind mode's air right click (Arcane and Swiftwolf). Speed 1.991 along the look vector. No gravity term: flies straight. No cost at spawn.
- In water: 4 smoke, sound `random.fizz` (1.0, pitch 1.2/(rand*0.2+0.9)), removed.
- Landed: removed on the next tick if the block is unchanged; otherwise it moves on at 0-20% velocity.
- Sky (y >= 127 and moving up): if raining: Klein 64 points -> thundering on (if off) with time 300 (else time +300), removed. Else redstone 1 -> the same, removed. Else removed. If not raining: removed. Costs 64 Klein points or 1 redstone.
- Hits (after 3 ticks in the air): the nearest living entity (any living entity) or the block raytrace:
  - Entity hit: at the entity's cell:
    - open to the sky and thundering: `ConsumeGSD(2)` -> lightning there plus 1 to 3 more strikes (random 0..2 extra).
    - open to the sky and raining: `ConsumeGSD(2)` -> one lightning.
    - open to the sky and clear, or not open to the sky: `ConsumeRSD(1)` -> push the entity: motion x += 2 * projectile x; y += 1.267; z += 2 * projectile z.
  - Then, for any hit (entity or block, or none): at the projectile's cell (the entity's cell if one was hit): if thundering and open to the sky and `ConsumeGSD(2)` -> lightning plus 1 to 3 more; else if raining and open to the sky and `ConsumeGSD(2)` -> one lightning.
  - Removed after the hit.
- `ConsumeGSD(2)` (for 2 strikes): 768 Klein points; else 2 glowstone dust; else 4 gunpowder; else 12 coal (damage 0); else 24 redstone; else 48 charcoal (coal damage 1, flag: message). Each option only if the one before it is short.
- `ConsumeRSD(1)`: 64 Klein points; else 1 redstone; else 2 charcoal (flag: message).
- Sounds: gust at spawn (from the ring), fizz in water.

### `EntityGrimArrow` (`ee\EntityGrimArrow.java`, 209 lines; read in full; base class `EntityEEProjectile` NOT READ)
- Subclass of `EntityEEProjectile` (abstract base, not read). Arrow item `yr.l`, name "Arrow", `craftingResults` 4 (not used here). Curvature 0.03 (gravity), slowdown 0.99 (no homing: velocity x0.99 per tick, x0.8 more in water, with bubble particles), speed 1.5 (homing steer speed), precision = 0.35 + random * 5 (per arrow), set in `b()`.
- Homing: true when the shooter is a player.
- Collidable (`l_`): not in ground and flying for at least 2 ticks.
- Flight (`tickFlying`, homing, after 3 ticks): if there is no target, the target is dead, or its state is not 0 (identity NOT READ): pick a new one. If the shooter is special (class `aaa`, identity NOT READ) its target is used; else the nearest living entity within 16 blocks that `canTarget` (living, not the shooter, in sight). If the shooter is a player and the target is not in sight: re-pick within 16. Steer toward the target's centre at speed 1.5 with precision.
- Gravity: with no target, velocity y -= 0.03 per tick (also when homing).
- Hit by an entity (`attackEntityFrom`): damage < 8 -> ignored. Otherwise (not in ground): velocity is set to the attacker's look vector; if homing: the old shooter becomes the target and the attacker becomes the shooter. Returns true.
- `canBeShot`: never another grim arrow.
- Damage and knockback: base class NOT READ.
- Ammo per arrow (`ConsumeReagent` in the Archangel's Smite): 14 Klein points, else 1 arrow, else 14 dirt, else 14 sand, else 14 cobblestone.
- Sounds: `random.bow` (0.8, pitch 0.8/(rand*0.4+0.8)) at each shot (from the Smite).

### `EntityPyrokinesis` (`ee\EntityPyrokinesis.java`, 252 lines; all read)
- Spawned by fire mode's air right click (Arcane) and the Ignition Ring's left click. Speed 1.999 along the look vector. `grab` = false (ray trace ignores liquids). No cost at spawn.
- Each tick: a smoke particle at its cell and 9 flame particles around it. In water: 4 smoke, sound `ee.sound.heal` (1.0, pitch 1.2/(rand*0.2+0.9)), removed.
- Hits (after 3 ticks in air): nearest living entity (not a player, not an item entity; ticks >= 2) or the block raytrace.
  - Entity hit: fire damage 2 (fire source); set on fire 100 ticks. Then the burst at the entity.
  - Block hit: the burst at the hit point. Removed.
- `fireBurst` (server only):
  - Sound `fire.ignite` (1.0, pitch rand*0.4+0.8) at the point.
  - If it has a player: living entities in the box +-2 around the point (player and item entities excluded): fire damage 5 and set on fire 100 ticks.
  - Cube +-1 (3 x 3 x 3): air or snow (78) -> fire (`pb.ar`).
  - Cube +-2 (5 x 5 x 5): obsidian (`pb.ap`) -> lava (`pb.C`, meta 0); sand (`pb.E`) -> glass (`pb.M`); ice (`pb.aT`) -> water (`pb.A`). Each cell with air above has a 1 in 5 chance of smoke and flame particles above.
  - Smoke and flame at the point.
- Costs: none.

### Zero Ring's ice projectile `uq` (`ee\ItemZeroRing.java:132`, also `ee\ItemArcaneRing.java:808`)
- NOT READ. Constructor called as `new uq(world, player)`. The class declaration was not found: searched `class uq`, `uq extends`, `extends nn` (the list there has no `uq`), `EntityEEProjectile` (only `EntityGrimArrow`), `EntityProjectileBase1` (no subclass line found).

---

## `EEMaps.hasDurationEffect` list (`ee\EEMaps.java` 251-256, registration 944-956)

- `hasDurationEffect(item)`: true if the item was registered with `addDurationEffectItem` (a map lookup; no other test).
- Registered (13 items, in this order): Harvest Goddess Band (`harvestRing`), Ring of Ignition (`ignitionRing`), Swiftwolf's Rending Gale (`swiftWolfRing`), Watch of Flowing Time (`watchOfTime`), Archangel's Smite (`grimarchRing`), Black Hole Band (`attractionRing`), Gem of Eternal Density (`eternalDensity`), Ring of Arcana (`arcaneRing`), Zero Ring (`zeroRing`), Soul Stone (`soulStone`), Body Stone (`bodyStone`), Life Stone (`lifeStone`), Mind Stone (`mindStone`).
- Not registered (so no timer runs): Void Ring, Evertide Amulet, Volcanite Amulet, Philosopher's Stone, Iron Band, Talisman of Repair, and all charged items without a timer.
- Used by `mod_EE` line 443 (per-tick player loop, item in hotbar, bit 1 on).

---

## NOT READ (this pass)
- `uq` (Zero Ring and Ring of Arcana ice projectile): class not found, see above.
- `EntityEEProjectile` base class (Grim Arrow damage and hit handling).
- Void Ring `PullItems` branch for class `bz` (lines 60+ of `ItemVoidRing.java`) and the class `bz` identity.
- `EEBase.updateWatchCycle` / `getWatchCycle` (the watch cycle function).
- `player.j(1)` (Mind Stone active), `player.aE()` (XP cap), `player.M` (fall distance field, identity assumed), `player.k.m(x,y,z)` (sky check, identity assumed), `EEProxy.dealFireDamage` body, `Entity.e(n)` (set on fire, seconds vs ticks assumed ticks).
- Generators `rb`, `i`, `sb`, `zz` (tree types).
- `qk.X` identity (not in `letters.json`).
- Classes `yy`, `nm`, `bt` (living entity classes used by the Arcana and Swiftwolf's push), `aaa` (special shooter class).
- `EEMaps.isFuel`, `EEMaps.isValidEDItem` bodies.
- Harvest band and Arcana: the `pb.m[id].a(...)` drop calls were read as "drop with chance, then a 1.0 drop" with the 0.05/0.25 chance as written; the `a()` drop function itself is NOT READ.
