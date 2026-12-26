# Equivalent Rust 2 (1.2.5): rings, amulets, bands, stones

Source: `assets/decompiled/EE2ClientV1.4.6.5`. Base rules (charge, toggle, keys, fuel) are in `items.md`; this file only adds what each item does. Letters: see `letters.json` (`pb.aS` = snow, `pb.aT` = ice, `pb.ap` = obsidian, `pb.ar` = fire, `pb.J` = oak log, `pb.K` = oak leaves, `pb.v` = dirt, `pb.E` = sand, `pb.w` = cobblestone, `yr.l` = arrow, `yr.aC` = redstone, `yr.m` = coal (damage 1 = charcoal), `yr.aT` = glowstone dust, `yr.M` = gunpowder). Block id 8 = flowing water, 10 = flowing lava, 78 = snow layer. Side numbers: 0 -Y, 1 +Y, 2 -Z, 3 +Z, 4 -X, 5 +X.

Shared pieces used below:

- **Aim** (`EEBase#direction`): looking down (pitch >= 55) = 0; looking up (pitch <= -55) = 1; otherwise horizontal 2..5 (2 = +Z, 3 = -X, 4 = -Z, 5 = +X by yaw quadrant).
- **Target offset** (in each right click): if the clicked block is snow (`pb.aS`), the target is the clicked block; else the target moves one block out of the clicked face (side 0: y-1, 1: y+1, 2: z-1, 3: z+1, 4: x-1, 5: x+1). If target y == 127, nothing happens.
- **Duration fuel** (`EEBase#ConsumeReagentForDuration`, used by rings with a timer): takes the first match, in this order, and sets the item's timer to:
  1. 32 Klein points (`consumeKleinStarPoint`) = 64 ticks
  2. Aeternalis fuel (1) = 16384
  3. Mobius fuel (1) = 4096
  4. `pb.bd` glowstone block (1) = 3072
  5. Alchemical coal (1) = 1024
  6. `yr.aT` glowstone dust (1) = 768
  7. `yr.M` gunpowder (1) = 384
  8. coal damage 0 (1) = 256
  9. `yr.aC` redstone (1) = 128
  10. charcoal (coal damage 1, 1) = 64
  If nothing matches, the timer is not changed.
- **Timer and active loop** (`mod_EE`, the per-tick player code, `mod_EE` lines 442-482): an item in the hotbar (`EEBase#quickBar`, not the whole inventory) runs its passive first (`doPassive`). Then, if its active bit 1 is set and the item is in `EEMaps#hasDurationEffect` (which items are in that list: NOT READ):
  - the timer drops by 1 per tick (Watch of Flowing Time differs: NOT READ here);
  - if the timer is <= 0, `ConsumeReagent(stack, player, false)` runs (fuel, or a refill for the items that override it);
  - if the timer is still <= 0, `doToggle` runs (the ring switches off); otherwise `doActive` runs.
  - Swiftwolf's active bit 2 has its own step (see below).
  Timers are stored per player per item (`EEBase#updatePlayerEffect`, a map keyed by the item), so two flags on one item share one timer.
- **Flight guard** (`mod_EE#disableSWRG`, quickbar): if the player is flying (`player.aT.b`, identity (?)) and the Swiftwolf band's bit 1 is set, the timer is refilled from fuel if empty, and if still empty the bit is toggled off. If the player is not flying and bit 1 is set, the bit is toggled off.

---

## Evertide Amulet (`ee\ItemEvertide.java`)

- Id: `equivalent_rust_2:evertide_amulet`. Charged item, maxCharge **4** (no active flag, so max damage 41; charge bar 0-4 levels). Stack size 1.
- No EMC, no fuel: every use is free. Each use that places water empties the charge (`resetCharge`, silent). Charge is not used by release or air click.
- Sprite: no change (no `b(int)` override). Damage: no change except the charge bar.

### Right click on a block (`ItemEvertide#a(aan, yw, xd, i, j, k, side)`)

- Client: returns false.
- Target: apply the target offset (above). Snow target: no offset.
- **Charge 0** (the else branch, `chargeLevel < 1`): if target is air or snow, `canPlaceBlockOnSide(8, ...)` holds, place flowing water (block 8) with meta from `this.a(damage)` (meta: NOT READ) via `world.d`, call the block's `onBlockAdded` and `onBlockPlacedBy`, play the block's place sound (`block.cb`, pitch x0.8). Returns true. One block only.
- **Charge > 0**: play `ee.sound.waterball` (0.8, pitch 1.5) at the player, swing the arm. Then by aim, every target in the shape that is air (0) or snow (78) becomes flowing water (block 8, `world.g`, meta 0). Other blocks are skipped. Range is set by charge `c` (1-4):
  - aim 0 (looking down): 3x3 square in X and Z at the target's height (half-size = c/7+1 = 1 for all c 0-4).
  - aim 1 (looking up): column upward, target y to target y+c (c+1 blocks).
  - aim 2: line along +Z, c+1 blocks (k to k+c), x and z fixed.
  - aim 3: line along -X (i to i-c).
  - aim 4: line along -Z (k to k-c).
  - aim 5: line along +X (i to i+c).
  - `c == 7` extra branches (wider shapes) can never run at max charge 4: NOT NEEDED.
- No fuel check, no cooldown. After the shape: `resetCharge(false)` (damage to 0, no sound), return true.

### Air right click (`ItemEvertide#a(aan, xd, yw)`, onItemRightClick)

- Client: return. Ray trace 5 blocks from the eyes (liquids not hit).
- If a block is hit: target = block offset by the face. Needs `player.e(i,j,k)` (edit permission) true, else nothing. If the target is air or has a non-solid material: `world.d(i,j,k, 8, 0)` (flowing water, meta 0). No charge used, no sound, no swing.

### Hold release (`doRelease`)

- Swing; sound `ee.sound.waterball` (0.6, pitch 1.0).
- Server only: spawns `EntityWaterEssence(world, player)` (projectile, see below). Charge is not used here.

### Toggle and Extra and Left click

- Toggle (`doToggle`): empty. Not `canActivate`, so no active flag.
- Extra (`doAlternate`): base, empty.
- Left click (`doLeftClick`): empty.

### Passive (hotbar, `doPassive`, every tick)

- If the player's air counter `Y()` < 0, set it to 0 (no drowning).
- Box 0.2 below the feet with water material: `EEBase#updatePlayerInWater(player, bool)` (effect body: NOT READ).

### Sounds
- `ee.sound.waterball` (0.8/1.5 on charge click; 0.6/1.0 on release; 0.8/1.5 is the same sound as the first branch).
- Placed-block sound from the block (block 8 place sound, pitch x0.8). Base charge tick/flash/break sounds apply as in `items.md`.

### Projectile: `EntityWaterEssence` (`ee\EntityWaterEssence.java`, read lines 1-120 only)
- Spawned from release. Thrown from the player's eyes, the velocity is the look direction, speed `calcVelo(..., 1.991, 1.0)`.
- Each tick (`J_`): when it is in the ground (`inGround`), it is removed when the block at its tile is unchanged; otherwise it is dropped (velocity scaled by random 0-0.2).
- When it touches water/lava (`g_()` in water): 4 smoke particles per tick, `random.fizz` (1.0, pitch 1.2/(rand*0.2+0.9)), then the entity is removed (line 120).
- Lines 121-237 (block hit, what it places or converts; `EntityWaterEssence` ends at 237): NOT READ.

---

## Volcanite Amulet (`ee\ItemVolcanite.java`)

- Id: `equivalent_rust_2:volcanite_amulet`. Charged item, maxCharge **4** (max damage 41, no active flag).
- Fuel (`ConsumeReagent(player, flag)`, per lava block placed or per air click; one call = one unit): first match wins:
  1. 64 Klein points (`consumeKleinStarPoint`)
  2. 1 redstone (`yr.aC`)
  3. 2 charcoal (coal damage 1, count 2), with the "out of reagents" message (flag true)
  If none, the unit fails.

### Right click on a block (`ItemVolcanite#a(aan, yw, xd, i, j, k, side)`)

- Client: return false. Block used: lava block 10.
- Target: offset as above.
- **Charge 0**: if target is air (0) and `canPlaceBlockOnSide(10, ...)`: if one fuel unit is consumed, place flowing lava (block 10, meta from `this.a(damage)`, NOT READ) with `onBlockAdded` and `onBlockPlacedBy`, place sound, return true. If no fuel: `resetCharge(true)` (break sound 0.5 / pitch 1.0), return false.
- **Charge > 0**: sound `ee.sound.transmute` (0.8, pitch 1.5), swing. Aim, shape and ranges exactly as the Evertide amulet (aim 0: 3x3, aim 1 column, aim 2-5 lines of c+1 blocks), except:
  - the target must be air (0) or snow (78), as with Evertide;
  - each placed block costs one fuel unit; if a unit cannot be paid, `resetCharge(true)` (break sound) and stop (blocks already placed stay, no further cost);
  - no `c == 7` branches (dead at max charge 4).
- After the shape: `resetCharge(false)`, return true.
- Cost per use: one fuel unit per lava block placed. No EMC.

### Air right click (`ItemVolcanite#a(aan, xd, yw)`)

- Client: return. Ray trace 5 blocks (liquids not hit).
- If a block is hit and edit permission holds: target = face offset. If the target is air or has a non-solid material AND one fuel unit is consumed: `world.d(i,j,k, 10, 0)` (lava, meta 0). Otherwise nothing.

### Hold release (`doRelease`)

- Swing; sound `ee.sound.transmute` (0.6, pitch 1.0).
- Server: spawns `EntityLavaEssence(world, player, flag)` where flag = charge >= 8 (never true at max charge 4). Projectile body: NOT READ.

### Extra (`doAlternate`) = `doVaporize` (free, no charge use)

- Sound `ee.sound.transmute` (0.8, pitch 1.5).
- Cube of radius `1 + charge` around the player's block (charge 0: 3x3x3; charge 4: 11x11x11).
- Every water block (material water, flowing or source) becomes air (0), with a `smoke` particle (motion 0, 0.1, 0) each. The first one also plays `random.fizz` (1.0, pitch 1.2/(rand*0.2+0.9)).
- Charge is not used; not reset.

### Toggle, Left click
- Toggle (`doToggle`): empty. Left click: empty.

### Passive (hotbar, every tick)
- If not fire-immune: `EEProxy#setPlayerFireImmunity(player, true)`.
- Box 0.2 below the feet with lava material: `EEBase#updatePlayerInLava(player, bool)` (body: NOT READ).

### Sounds
- `ee.sound.transmute` (0.8/1.5 charge/shape; 0.6/1.0 release), `random.fizz`, plus base break sound.

### Projectile: `EntityLavaEssence` (`ee\EntityLavaEssence.java`): NOT READ.

---

## Ring of Ignition (`ee\ItemIgnitionRing.java`)

- Id: `equivalent_rust_2:ring_of_ignition`. Charged, maxCharge **4**, `canActivate` true. Max damage 84 (k = 1). Active bit 1.
- Sprite: `b(int)` returns the base icon index `bS` when off, `bS + 1` when on (`bS` identity: NOT READ).

### Right click in air (`ItemIgnitionRing#a(aan, xd, yw)`)
- Sound `ee.sound.wall` (1.0, pitch 1.0) on both sides. Server: `doBreak(stack, world, player)`. Charge 0: sound only.

### Toggle (base `doToggle`, not overridden)
- Active: damage -1, off, sound `ee.sound.break` (0.8, pitch 1/(rand*0.4+0.8)). Else damage +1, on, sound `ee.sound.heal` (same volume and pitch formula).

### Release (`doRelease`)
- Sound `ee.sound.wall` (1.0, 1.0), server `doBreak`.

### Extra (`doAlternate`): empty.

### Left click (`doLeftClick`)
- Swing; sound `ee.sound.wall` (1.0, 1.0); server spawns `EntityPyrokinesis(world, player)` (body: NOT READ).

### Fire wall (`doBreak`, charge c > 0; does nothing at charge 0)
- Facing from yaw: `yaw = (gk.c(yawDeg*4/360 + 0.5) & 3)`, origin = player block.
- Loop: depth `longBy` -1..1, height `highBy` -2..1, width `wideBy` -3c..3c.
  - yaw 3: x = origin.x + longBy, z = origin.z + wideBy.
  - yaw 2: x = origin.x + wideBy, z = origin.z - longBy.
  - yaw 1: x = origin.x - longBy, z = origin.z + wideBy.
  - yaw 0: x = origin.x + wideBy, z = origin.z + longBy.
- A target gets `fire` (`pb.ar`, `world.g`) when it is air or snow (78) AND the block below it is not air.
- Size: 3 deep x 4 high x (6c+1) wide. Charge 1: 84 positions max; charge 4: 300 max.
- Cost: none here (no fuel).

### Active (`doActive`, while bit 1 is on and the timer is running: `doBurn`, per tick)
- Duration: fuel timer (see shared section). Cost: 1 fuel unit each time the timer runs out (table above).
- Living entities (`yy`) in the box +-5 around the player: each has a 1-in-30 chance per tick to take 5 fire damage (`EEProxy#dealFireDamage(entity, 5)`) and `setFire(60)` (1.2.5 `Entity.e(int)`: seconds (?)).
- Fire spread: for each cell in the cube -4..4 (x, y, z), excluding the centre column (a cell is skipped unless `(x<=-2 or x>=2 or y!=0) and (z<=-2 or z>=2 or y!=0)`), with a 1-in-120 chance per tick:
  - if the cell is air and the cell below is not air: fire.
  - else if the cell or any of its 6 face neighbours is oak log (`pb.J`) or oak leaves (`pb.K`): the cell becomes fire.

### Passive (hotbar, every tick)
- Each of the 9 cells one below the feet (x+-1, y-1, z+-1): fire becomes air.

### Sounds
- `ee.sound.wall` (1.0, 1.0) on right click, release, and left click. Toggle sounds as base.

### Projectile: `EntityPyrokinesis` (`ee\EntityPyrokinesis.java`, 252 lines): NOT READ.

---

## Zero Ring (`ee\ItemZeroRing.java`)

- Id: `equivalent_rust_2:zero_ring`. Charged, maxCharge **4**, `canActivate` true. Max damage 84. Active bit 1.
- Sprite: `b(int)` = `bS` off, `bS + 1` on.

### Right click in air (`ItemZeroRing#a`) and Release (`doRelease`)
- Sound `ee.sound.wall` (1.0, 1.0). Server `doBreak(stack, world, player)` (runs at charge 0 too).
- Area (flat, not facing): X and Z from -(c+1) to (c+1), height from player y-2 to y+1 (`highBy`). Size (2c+3) x (2c+3) x 4. Charge 0: 3x3x4; charge 4: 11x11x4.
- For each (x, y+highBy, z):
  1. if the cell below is non-air, that block is solid (`pb.m[id].a()`, (?)) and its material is solid, and the cell is air: place snow layer (`pb.aS`).
  2. if the cell is water (material water) and the cell above is air: ice (`pb.aT`).
  3. if the cell is lava (material lava), the cell above is air and the cell's meta is 0 (source): obsidian (`pb.ap`).
- No cost here.

### Active (`doActive` -> `doFreezeOverTime`, while bit 1 on, timer as above)
- Cost: 1 fuel unit each time the timer runs out.
- Living entities (`yy`) in the box +-5: if motionX > 0 or motionZ > 0, motionX and motionZ are multiplied by 0.2. (Written as is; the Y motion is not changed.)
- Cells in the cube -4..4 with the same skip rule as the fire wall:
  - 1-in-20: if the cell below is solid and the cell is air: snow layer.
  - 1-in-3: water with air above: ice.
  - 1-in-3: lava with air above and meta 0: obsidian.

### Left click (`doLeftClick`)
- Swing; sound `random.bow` (0.5, pitch 0.4/(rand*0.4+0.8)); server spawns `uq(world, player)` (class `uq`, identity NOT READ).

### Toggle (base), Extra (empty), passive (none, base empty).

---

## Swiftwolf's Rending Gale (`ee\ItemSwiftWolfRing.java`)

- Id: `equivalent_rust_2:swiftwolfs_rending_gale`. Maxcharge **0** (no charge bar). `canActivate` (bit 1) and `canActivate2` (bit 2). Flags stored in damage.
- Sprite: `bS` none; `bS+1` bit 1 only; `bS+2` bit 2 only; `bS+3` both.

### Right click in air (`a(aan, xd, yw)`) and Release (`doRelease`)
- Right click: client returns; server `doGale`. Release: `doGale` on both sides.
- `doGale`: sound `ee.sound.gust` (0.6, 1.0); server spawns `EntityWindEssence(world, player)` (projectile: NOT READ beyond the class name, `ee\EntityWindEssence.java`).

### Toggle (`doToggle` = base toggle of bit 1, then a flight check)
- Base: bit 1 on/off, damage +-1, sounds as base.
- After: if bit 1 is now off, and the player is not in water and not in lava (`EEBase#isPlayerInWater`, `isPlayerInLava`), flight is cleared (`player.aT.b = false`, identity (?)).

### Extra (`doAlternate`) = `doToggle2` (base: bit 2 on/off, damage +-2, sounds as base).

### Left click (`doLeftClick`): empty.

### Active bit 2 (`doActive`, only when bit 2 is set: `doInterdiction`)
- Timer: the item's shared timer, decreased by 2 per tick (in `mod_EE`). When it runs out, `ConsumeReagent` runs (fuel), and if still empty `doToggle` runs; `doToggle` toggles bit 1, not bit 2 (as written; likely a bug: bit 2 is not switched off by its own timer).
- Entities in the box +-5 around the player (`yy`, `nm` and `bt` classes; the last two identities NOT READ):
  - Players are skipped.
  - Distance d (player centre to entity centre). d4 = dist^4. Applies only when `d4 <= 6^4`, i.e. dist <= 6 blocks.
  - Increments: `x = -(dx*0.02/d4)*216`, `y = -(dy*0.02/d4)*216`, `z = -(dz*0.02/d4)*216`.
  - x and z: if > 0 then +0.12; if < 0 then -0.12 (pushes away from the player).
  - y: if > 0.2 or < -0.1, y = +0.12 (both branches set +0.12, as written); otherwise unchanged.
  - Added to the entity's motion.

### Active bit 1 (`doActive` does nothing for bit 1 itself; the bit-1 timer runs fuel)

### Passive (hotbar, every tick)
- If fall distance `player.M` >= 0, it is set to 0 (fall damage never accrues). `M` identity (?).

### Sounds
- `ee.sound.gust` (0.6, 1.0). Toggle sounds as base.

### Projectile: `EntityWindEssence` (`ee\EntityWindEssence.java`, 275 lines): NOT READ.

---

## Archangel's Smite (`ee\ItemGrimarchRing.java`)

- Id: `equivalent_rust_2:archangels_smite`. Maxcharge **0** (no bar). `canActivate` (bit 1). Flags in damage.
- Sprite: none (no `b(int)` override).

### Ammunition: `ConsumeReagent(player)` (one call = one arrow)
First match wins:
1. 14 Klein points (`consumeKleinStarPoint`)
2. 1 arrow (`yr.l`)
3. 14 dirt (`pb.v`)
4. 14 sand (`pb.E`)
5. 14 cobblestone (`pb.w`)
If none: fire nothing.

### Shooting (`doBreak(stack, world, player, count)`)
- Loop: while count > 0, take one ammo unit; if none, stop. For each unit: sound `random.bow` (0.8, pitch 0.8/(rand*0.4+0.8)), spawn `EntityGrimArrow(world, player)` (`EntityEEProjectile` subclass: body NOT READ), count -= 1.

### Right click in air (`a(aan, xd, yw)`)
- Sound `random.bow` (0.8, same pitch) on both sides. Server: `doBreak(1)`.

### Left click (`doLeftClick`)
- Sound `random.bow` (0.8, same pitch). Server: `doBreak(10)` (up to 10 arrows, one per ammo unit).

### Release (`doRelease`)
- If `canActivate` (true): bit 1 toggles: if on, damage -1, sound `ee.sound.break` (0.8, pitch 0.8/(rand*0.4+0.8)); else damage +1, sound `ee.sound.heal` (same).

### Active bit 1 (`doActive` = `doBreak(1)`, once per tick)
- Timer: the item's timer is set to 100 by `ConsumeReagent(stack, player, flag)` = `updatePlayerEffect(item, 100)` (no fuel cost). When it reaches 0 it is refilled to 100, so the ring stays active until toggled off. Each active tick fires one arrow if ammo is available.

### Toggle (base, bit 1). Extra (`doAlternate`): empty. Passive: empty.

---

## Black Hole Band (`ee\ItemAttractionRing.java`)

- Id: `equivalent_rust_2:black_hole_band`. Maxcharge **0** (no bar). Stack size 1 (`bR = 1`). `canActivate` (bit 1). Flags in damage.
- Sprite: `bS` off, `bS+1` on (`b(int)` override).

### Right click in air (`a(aan, xd, yw)`)
- Client: return. Ray trace 5 blocks, liquids INCLUDED.
- If a block is hit, the first of these that matches is removed (set to air, one block per click):
  1. hit block is water material
  2. block above the hit block is water material
  3. hit block is lava material
  4. block above is lava material
- No cost, no sound, no swing, no cooldown.

### Toggle (overridden `doToggle`)
- On: damage = 1, sound `ee.sound.heal` (0.8, pitch 1/(rand*0.4+0.8)). Off: damage = 0, sound `ee.sound.break` (0.8, same pitch).
- No fuel check here.

### Active (`doActive`, server only, per tick while on)
- Timer: `ConsumeReagent` = `updatePlayerEffect(item, 200)` (no fuel cost); refilled to 200 when it hits 0, so the band stays on until toggled off.
- Pull, radius 10 (box +-10 around the player) for three entity sets:
  - item entities of exact class `fq` (EntityItem),
  - `EntityLootBall` (exact class),
  - class `bz` (identity NOT READ).
- Each entity within 6 blocks (dist^4 <= 6^4) gets motion added: per axis `d * 0.02 / dist^4 * 216`, clamped to +-0.1, then multiplied by 1.2 and added. (d = player centre minus entity centre; so the pull is toward the player.)

### Release (`doRelease`), Extra, Left click, passive: empty (base).

---

## Still NOT READ in this file
- Iron Band (`baseRing`, class not yet found in EEItem; the name "Iron Band" is at `EEItem.java:202`).
- Ring of Arcana (`ItemArcaneRing`, 973 lines): NOT READ.
- Void Ring (`ItemVoidRing`), Harvest Goddess Band (`ItemHarvestRing`), Gem of Eternal Density, Watch of Flowing Time, Body/Soul/Life/Mind stones, Talisman of Repair: NOT READ.
- Projectile bodies: `EntityWaterEssence` lines 121-237, `EntityLavaEssence`, `EntityWindEssence`, `EntityGrimArrow` (`EntityEEProjectile`), `EntityPyrokinesis`, class `uq` (Zero Ring left click): NOT READ.
- `EEMaps#hasDurationEffect` list (which items use the timer): NOT READ.
- `EEBase#updatePlayerInWater`, `updatePlayerInLava`, `EEProxy#setPlayerFireImmunity`: NOT READ.
- Letters not identified: `bS` (icon index), `M` (fall distance), `aT.b` (flight), `Y()` (air), block `pb.m[id].a()` (solid test), `bz`, `nm`, `bt`, `yy` (living entity class identity), `uq`.

---

## Iron Band (`EEItem.baseRing`, `ee\EEItem.java:81`)

- Id: `equivalent_rust_2:iron_band`. Class `ItemStackable` (plain stackable item, no charge, no bar, no active flag, no key or hook overrides in this class). Nothing happens on use, toggle, or in the inventory. Its only role is as an ingredient (recipes: not in this file).

---

## Talisman of Repair (`ee\ItemRepairCharm.java`)

- Id: `equivalent_rust_2:talisman_of_repair`. Class `ItemModEE` (not charged), stack size 1.
- Tick (`a(aan, xd, nn, int, boolean)`): if the holder is a player, `doRepair` runs every tick, for any slot in the inventory (`player.ap.a` main, `player.ap.b` armour).
- `doRepair`: for each slot, if the stack's item is in the repair table at index j, and its damage >= the table value, and `Consume` of covalence dust (`EEItem.covalenceDust`, count 1, damage = type) succeeds: damage -= table value. One repair per slot per tick (break after one).
- Covalence dust type by table index j: type 1 for j in 10-19, 29-40, 45, 47; type 2 for j in 20-24, 41-44; type 0 for the rest (0-9, 25-28, 46, 48).
- Repair table (item: dust cost in table value, index):
  - 0 wooden pickaxe 20; 1 wooden shovel 50; 2 wooden sword 30; 3 wooden axe 20; 4 wooden hoe 30
  - 5 stone pickaxe 44; 6 stone sword 120; 7 stone shovel 65; 8 stone axe 44; 9 stone hoe 65
  - 10 iron pickaxe 85; 11 iron shovel 250; 12 iron sword 125; 13 iron axe 85; 14 iron hoe 125
  - 15 golden pickaxe 10; 16 golden shovel 25; 17 golden sword 15; 18 golden axe 10; 19 golden hoe 15
  - 20 diamond pickaxe 520; 21 diamond shovel 1550; 22 diamond sword 785; 23 diamond axe 520; 24 diamond hoe 785
  - 25 leather helmet 8; 26 leather chestplate 6; 27 leather leggings 7; 28 leather boots 7
  - 29 iron helmet 31; 30 iron chestplate 24; 31 iron leggings 26; 32 iron boots 33
  - 33 chainmail helmet 16; 34 chainmail chestplate 12; 35 chainmail leggings 13; 36 chainmail boots 16
  - 37 golden helmet 16; 38 golden chestplate 12; 39 golden leggings 13; 40 golden boots 16
  - 41 diamond helmet 78; 42 diamond chestplate 46; 43 diamond leggings 52; 44 diamond boots 64
  - 45 flint and steel 60; 46 fishing rod 60; 47 shears 235; 48 bow 128
- No sprite change, no sounds, no key actions (base).

---

## Void Ring (`ee\ItemVoidRing.java`, read lines 1-200 of 458)

- Id: `equivalent_rust_2:void_ring`. Class `ItemVoidRing`, `super(i, 0)`: maxCharge 0, no bar, no canActivate in the lines read (the rest: NOT READ).
- Sprite (`b(int)`): damage 0 -> `bS`, damage 1 -> `bS+1`, else `bS`.
- Passive (`doPassive`, lines 195-200): if `isActivated(stack)`, runs `doAttraction` and `doCondense` (both NOT READ, lines 200+).
- Release (`doRelease`) = `doTeleport`: no cost, no sound, no cooldown. Ray trace 150 blocks, liquids included (`world.a(vec3d, vec3d1, true)`). If a block is hit:
  - face offset from the hit side: face 0 (bottom) moves to y-2; 1 to y+1; 2 to z-1; 3 to z+1; 4 to x-1; 5 to x+1.
  - 32 `portal` particles at the target (y + random 0-2).
  - If the target cell and the cell above it are both air (0): the player is moved there (`entityplayer.j(i,j,k)`).
  - Player fall distance `M` set to 0.
- Right click in air (`a(aan, xd, yw)`): client return. Server `doDisintegrate`: ray trace 5 blocks, liquids included. If hit: remove one liquid block by this order: hit block is water (material water); block above is water; hit block is lava; block above is lava (set to air). No cost, no sound.
- Sounds: none in lines 1-200.
- Lines 200-458 (the rest of `doPassive` target methods `doAttraction`, `doCondense`, the toggle and key overrides, and the active behaviour): NOT READ.

---

## Still NOT READ (after this pass)
- Ring of Arcana (`ItemArcaneRing`, 973 lines).
- Void Ring lines 200-458 (`doAttraction`, `doCondense`, other overrides).
- Harvest Goddess Band (`ItemHarvestRing`, 502 lines).
- Gem of Eternal Density (`ItemEternalDensity`, 246 lines), Watch of Flowing Time (`ItemWatchOfTime`, 92), Body Stone (read: see below), Soul Stone (`ItemSoulStone`, 109), Life Stone (`ItemLifeStone`, 120), Mind Stone (`ItemMindStone`, 86): NOT READ except as stated.
- Body Stone (`ee\ItemBodyStone.java`, read): charged, `super(i, 0)` (no bar), `weaponDamage` 1, `canActivate` true (bit 1). Sprite `bS` off, `bS+1` on. Timer: `ConsumeReagent` = `updatePlayerEffect(item, 200)` (no fuel cost; refilled at 0 as the rings above). Fuel burn for heals: `burnFuel`: takes 4 fuel units from the stack's fuel counter; if short, `ConsumeReagent` base (`fuelRemaining` refill, see `items.md`), then 4 again; if still short, false. Heal (`doHeal`): if food level `< 19` and burn succeeds, food +1 (`EEProxy#getFoodStats(player).a(1, 1.0F)`). Right click (`a`): sound `ee.sound.heal` (0.8, pitch 1/(rand*0.4+0.8)); server `doHeal(2)` (heal up to 2 times? : one food point per call; called once here). Release: sound as above, server `doHeal(2)`. Active (`doActive`): while food < 19, every 10 ticks `doHeal(1)`. Toggle: `canActivate` base behaviour as written (bit 1 on/off, sounds break/heal). Passive, Extra, Left click: empty.
- Projectiles and entities: `EntityWaterEssence` lines 121-237, `EntityLavaEssence`, `EntityWindEssence`, `EntityGrimArrow`, `EntityPyrokinesis`, class `uq`, class `bz`, `nm`, `bt`, `yy`: NOT READ (except the first 120 lines of the water essence).
- `EEMaps#hasDurationEffect` list: NOT READ. `EEBase#updatePlayerInWater`, `updatePlayerInLava`, `EEProxy#setPlayerFireImmunity`, `EEProxy#dealFireDamage`, `EEBase#direction` (read), `EEBase#ConsumeReagentForDuration` (read).
- Identities not confirmed: `bS` (icon index), `M` (fall distance), `aT.b` (flight ability), `Y()` (air), `pb.m[id].a()` (solid test), `Entity.e(int)` (setFire seconds (?)).
