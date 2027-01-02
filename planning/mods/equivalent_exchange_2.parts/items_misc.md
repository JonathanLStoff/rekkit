# Equivalent Rust 2 (1.2.5): misc items

Source: `assets/decompiled/EE2ClientV1.4.6.5`. Letters: see items.md (letter table). Ids: `equivalent_rust_2:<snake_name>`.
Armour slot numbers (`slot` in getProperties, item constructor 3rd arg): 0 helmet, 1 chest, 2 legs, 3 boots.
Inventory array: `ap.b[0]` boots, `b[1]` legs, `b[2]` chest, `b[3]` helmet (as EEBase reads them).

## Gem armour: abyss helmet, infernal armor, gravity greaves, hurricane boots

Ids and classes (`EEItem` lines 137-146, names 171-174, `ItemRedArmorPlus` = `equivalent_rust_2` gem line):
- `equivalent_rust_2:abyss_helmet`: redMatterHelmetP, `ItemRedArmorPlus`, slot 0.
- `equivalent_rust_2:infernal_armor`: redMatterArmorP, `ItemRedArmorPlus`, slot 1.
- `equivalent_rust_2:gravity_greaves`: redMatterGreavesP, `ItemRedArmorPlus`, slot 2.
- `equivalent_rust_2:hurricane_boots`: redMatterBootsP, `ItemRedArmorPlus`, slot 3.
- Plain red matter pieces (`ItemRedArmor`, EEItem 133-136) use the same logic with the weaker numbers below.
- Dark matter pieces are `ItemDarkArmor` (base class).
- Class chain: `ItemRedArmorPlus extends ItemRedArmor extends ItemDarkArmor extends ql (ItemArmor)`. Material `cg.e`.

Durability and stack:
- Constructor `g(0)`: max damage 0, so no durability bar. `bR` not set here (stack size from base).
- `damageArmor` is empty: armour takes no durability damage. (`ItemDarkArmor#damageArmor`)

Damage reduction (`getProperties(player, armor, source, damage, slot)`, returns ArmorProperties(priority, ratio, max)):
- `ItemRedArmorPlus#getProperties`:
  - helmet (slot 0) and source `md.i`: (1, 1.0, 15). (`md.i` DamageSource identity NOT READ)
  - chest or legs (slot 1, 2): (0, 0.3, 375).
  - helmet or boots (slot 0, 3) for other sources: (0, 0.2, 250).
- `ItemRedArmor#getProperties` (plain red matter):
  - helmet and `md.i`: (1, 1.0, 10).
  - chest or legs: (0, 0.3, 225).
  - helmet or boots: (0, 0.2, 150).
- `ItemDarkArmor#getProperties` (dark matter, base):
  - helmet and `md.i`: (1, 1.0, 5).
  - chest or legs: (0, 0.3, 150).
  - helmet or boots: (0, 0.2, 100).
- `ItemDarkArmor#getArmorDisplay`: slot 0 or 3 gives 4; slot 1 or 2 gives 6.

Textures (`getArmorTextureFile`, worn layer):
- `ItemRedArmorPlus`: `/ee/art/armor/redmatterplus_1.png`, or `redmatterplus_2.png` for the greaves branch.
- `ItemRedArmor`: `/ee/art/armor/redmatter_1.png`, or `redmatter_2.png` for the greaves branch.
- Java quirk, as it stands: both branches compare the stack id with the DARK MATTER ids (`EEItem.darkMatter*.bQ`), never the red ids. So every red piece gets `_1`, never `_2`. Port as the original, or log the gap.
- Dark matter: `darkmatter_1.png` (helmet, chest, boots) and `darkmatter_2.png` (greaves).
- Sprite sheet for the item icon: `/ee/art/sprites/eqexsheet.png` (`ItemDarkArmor#getTextureFile`).

Ability state (`EEBase`, static HashMaps per player, not saved to NBT):
- Offensive flag: `updatePlayerArmorOffensive(player, flag)` flips it; chat `item.cast.armorOffensiveOn` ("RM Infernal Offensive Mode Active.") or `armorOffensiveOff` ("RM Infernal Offensive Mode Disabled.") when flag is true. `getPlayerArmorOffensive` reads it. (`EEBase#updatePlayerArmorOffensive`)
- Movement flag: `updatePlayerArmorMovement(player, flag)` flips it; chat `item.cast.armorMovementOn` ("RM Infernal Movement Enhancement Active.") or `armorMovementOff` ("RM Infernal Movement Enhancement Disabled."). (`EEBase#updatePlayerArmorMovement`)
- Both flags start false.

Key actions when the held slot is empty (`EEBase#doAlternate`, `#doRelease`, `#doToggle`, `#doCharge`; a held charged item takes the key instead):
- Extra key (`doAlternate` -> `armorCheck`): if chest (`b[2]`) is `ItemRedArmorPlus` and offensive is on: explosion at the player's position, `Combustion` strength 4.0, `doExplosionA()` then `doExplosionB(true)`.
- Release key (`doRelease` -> `helmetCheck`): if helmet (`b[3]`) is `ItemRedArmorPlus` and offensive is on: ray from the eye (eye y = y + 1.62 - yOffset, along the look vector) 150 blocks. If it hits a block, the world calls `world.e(new d(world, x, y, z))` on the hit block (class `d` NOT READ).
- Toggle key (`doToggle`): if boots (`b[0]`) is `ItemRedArmorPlus` and cooldown <= 0: flip movement, cooldown = 20 ticks.
- Charge key (`doCharge`): if chest (`b[2]`), legs (`b[1]`) or helmet (`b[3]`) is `ItemRedArmorPlus` and cooldown <= 0: flip offensive, cooldown = 20 ticks. Boots do not count. (Shift + charge with a held charged item uncharges; not armour.)
- Cooldown: per player (`getPlayerToggleCooldown`, NOT READ for the tick-down).

Per-tick effects (`EEBase#doJumpTick`, `EEBase#doSneakTick`; the callers are NOT READ):
- Hurricane boots, jump (`bootsCheck`): if boots `ItemRedArmorPlus` and movement is on: player motionY += 0.1.
- Gravity greaves, sneak (`greavesCheck`): if legs `ItemRedArmorPlus` and offensive is on: player motionY -= 0.97, then `doShockwave`.
- `doShockwave` (pushes, each entity gets motionX += 0.2 / dx, motionY += 0.06 (float), motionZ += 0.2 / dz, where dx = entity.x - player.x and dz = entity.z - player.z; no clamp, so dx 0 gives infinity):
  1. Living entities (`acq`) in a box of +-7 blocks around the player, skipping players (`yw`).
  2. Class `nm` in a box of +-5 blocks, no player check (identity NOT READ).
  3. Class `bt` in a box of +-5 blocks, no player check (identity NOT READ).
- Flight: none in these functions. Step-up: none. Water: none. The only movement effects are the boots jump boost and the greaves shockwave.

Port note: the Java's flags and cooldown live in memory; a port keeps them the same unless a shared helper exists.

## Klein stars (`ItemKleinStar`, `EEBase` helpers)

Ids and names (`EEItem` 112-117, names 211-216), all `ItemKleinStar`, level 1-6:
- level 1: `equivalent_rust_2:klein_star_ein` ("Klein Star Ein")
- level 2: `klein_star_zwei` ("Klein Star Zwei")
- level 3: `klein_star_drei` ("Klein Star Drei")
- level 4: `klein_star_vier` ("Klein Star Vier")
- level 5: `klein_star_sphere` ("Klein Star Sphere")
- level 6: `klein_star_omega` ("Klein Star Omega")
Level = `EEBase#getKleinLevel(id)` (1-6, 0 for other ids). `isKleinStar(id)` is true for the six ids.

Item: stack size 1 (`bR = 1`), max damage 1001 (`g(1001)`), no charge (`ItemKleinStar` passes maxCharge 0). Points are an NBT int `points`.

Max points (`ItemKleinStar#getMaxPoints`):
- level 1: 50000
- level 2: 200000
- level 3: 800000
- level 4: 3200000
- level 5: 12800000
- level 6: 51200000

Bar (`ItemKleinStar#onUpdate`, run from the inventory tick `a(...)` on the server, and from every add/take):
- points == 0: damage 0 (full bar).
- points <= divisor-limit (the max above): damage = 1001 - points / D, where D = 50, 200, 800, 3200, 12800, 51200 for levels 1-6 (integer division).
- points above the max: damage = 1.
- Since D = max / 1000, the bar is about 1001 - points * 1000 / max.

Helpers (`EEBase`, static; all return false on the client, `EEProxy.isClient(world)`; take an item stack or player):
- `addKleinStarPoints(ist, i, world)`: if the stack is a Klein star and `points <= max - i`, points += i, then `onUpdate`, return true. If it would overflow, return false and nothing changes (no partial add).
- `takeKleinStarPoints(ist, i, world)`: if `points >= i`, points -= i, `onUpdate`, return true. Else false.
- `consumeKleinStarPoint(player, i)`: walks the player's inventory slots in order, and returns true on the first Klein star where `takeKleinStarPoints(stack, i)` succeeds. Returns false on the client or for a null player. Used for fuel (32 points, see items.md) and by others.
- `canIncreaseKleinStarPoints(stack, world)`: client false; true when the stack is a Klein star with `damage - 1 != 0` (only checked as written).

Doubling/merging recipe (crafting):
- Recipes (`EEMaps` 1295-1306): klein_star_ein = 3x3 `F F F / F D F / F F F` with F = `EEItem.mobiusFuel`, D = diamond (`yr.n`). Each next level = 2x2 `F F / F F` where F = the previous level's star with damage -1 (any damage, so any points).
- Each output is registered for merge (`EEMaps#addKleinForMerge` -> `EEMergeLib.addMergeOnCraft`, a set of item ids). The set holds levels 1-6.
- Merge rule (`EEBase#setupCraftHook`, `onTakenFromCrafting`): if the crafted output is in the merge set: sum the points of every Klein star in the craft grid whose points > 0, and set the output's points to that sum. No clamp to the output's max is written here (as written). Other inputs are ignored.
- Points are the sum of inputs, so the grid's stars are all used for their points, not only the first.

Right click (use) on a Klein star (`ItemKleinStar#doAlternate`, the Extra key with the star held): chat "This Klein Star currently holds <points> EMC." (the number is `points` in plain form). Charge, uncharge and toggle do nothing for stars.

## Tool, hammer and sword modes (`EEBase` helpers)

Stored per player in static HashMaps (`playerToolMode`, `playerHammerMode`, `playerSwordMode`). Not saved. First read of a player returns the default and writes it.

Tool mode (int, 0-3; `getToolMode`, `updateToolMode`):
- Default 0. `updateToolMode` cycles 0 -> 1 -> 2 -> 3 -> 0.
- Chat after each change: mode 0 "Tool 1x standard mode active." (`item.cast.modenormalshot`); mode 1 "Tool 3x tall-shot mode active." (`modetallshot`); mode 2 "Tool 3x wide-shot mode active." (`modewideshot`); mode 3 "Tool 3x long-shot mode active." (`modelongshot`).
- Read by the dark tools (`ItemDarkPickaxe` lines 31-34 branch on mode 1 and 2; effect NOT READ).

Hammer mode (boolean; `getHammerMode`, `updateHammerMode(player, flag)`):
- Default false. Each call flips it.
- Chat only when `flag` is true: true gives "Tool Mega-Impact mode." (`item.cast.modemegaimpact`); false gives "Tool Normal-Impact mode." (`modenormalimpact`).

Sword mode (boolean; `getSwordMode`, `updateSwordMode(player)`):
- Default false. Each call flips it. No flag; the chat always shows.
- true: "Sword Slay-All mode." (`item.cast.modekillall`); false: "Sword Slay-Aggro mode." (`modekillaggro`).

## Alchemical bag (`ItemAlchemyBag`, `AlchemyBagData`)

Item: `ItemAlchemyBag extends ItemEECharged`, id `equivalent_rust_2:<colour>_alchemical_bag`, one id per damage 0-15 (`EEItem.alchemyBag`, `ItemAlchemyBag#b(int)` icon = base index + damage). Stack size 1 (`bR = 1`), `a(true)` (has subtypes). No charge (maxCharge 0).
Colour names and per-damage order: NOT READ (the lang/addName entries for `alchemyBag` were not found; see the report).

Use: right click on a block or air, and the Extra key, open `GuiIds.ALCH_BAG` (this item's GUI) for the stack damage. Client does not open it when `ModLoader.getMinecraftInstance().l()` (a GUI already open).

Data (`AlchemyBagData`, a world save file per bag, key `"bag_" + playerName + damage`; the same key is used by the inventory tick and the GUI, so each player has one bag per colour):
- `items` array of 113 slots. `a()` (inventory size shown) = 104 slots (0-103). Slot 103 is the overflow slot: a stack that does not fit in 0-102 goes into 103, and if 103 cannot take it, it is dropped as an EntityItem at the player with pickup delay 1 (`PushStack(ItemStack, player)`). Slots 104-112 are only used by the non-player `PushStack` fallback and are not in the GUI.
- Max stack in a slot: 64 (`d()`). `setInventorySlot` clamps to 64.
- Saved NBT: `voidOn`, `repairOn`, `condenseOn`, `eternalDensity` (slot index), `Items` (list with `Slot`).
- Flags are not stored by hand: `j()` (rescan) sets them from the slots (below) and runs after every slot change.

Talisman and ring scan (`AlchemyBagData#j`, after every slot change):
- Any slot holding `EEItem.repairCharm`: `repairOn` = true.
- Any slot holding `EEItem.voidRing`: `eternalDensity` = that slot; sets the ring's bit 1 (`active`) on; `condenseOn` = true (via the eternal density index) AND `voidOn` = true (it also counts as attraction).
- Any slot holding `EEItem.eternalDensity`: `eternalDensity` = that slot; bit 1 set; `condenseOn` = true.
- Any slot holding `EEItem.attractionRing`: `voidOn` = true; bit 1 set.
- Setting bit 1 is a damage +1 when the bit is clear, plus `active` = true.

Per tick (`AlchemyBagData#onUpdate(world, player)`, run from `ItemAlchemyBag#a(stack, world, entity, ...)` every inventory tick on the server for the holder; first call runs `j()`):
1. `repairOn`: `doRepair`. Every 20 ticks (timer counts 0-20, repairs when it reaches 20, then resets): for each slot 0-103 with an item whose id is NOT in `EEMaps.chargedItems` and whose damage >= 1 and which is damageable (`e()`): damage -= 1. (Charged items are skipped; they are charged, not repaired.)
2. `condenseOn`: `doCondense(items[eternalDensity])`. As written the branch that would move EMC is empty, so this does nothing. Its helper tier code (`AnalyzeTier`, `ConsumeMaterialBelowTier`, `getProduct`, `roomFor`, `PushStack`) is never reached with an effect.
3. `voidOn`: the attraction pull runs ONLY on the first bag (lowest damage 0-15) in the player's inventory that has `voidOn` set. The loop checks each colour 0-15 that the player holds; the first one with `voidOn` is the owner, and only that bag runs `doAttraction`.
4. `markForUpdate`: resync to the client (`a()` call), no effect on items.

`doAttraction(player)` (only the owner bag):
- Item entities (`fq`) and loot balls (`EntityLootBall`) within 10 blocks of the player are pulled. Pull: d = player.x + 0.5 - item.x (same for y, z). d4 = (d^2 + d1^2 + d2^2) squared. If d4 <= 6^4 (1296): each axis v = d * 0.02 / d4 * 216, clamped to +-0.1, then motion += v * 1.2.
- Item entities and loot balls within 0.55 blocks of the player are taken: each `ItemStack` goes into the bag with `PushStack(ItemStack)`, the entity is removed. A loot ball's contents are pushed one by one, then the ball is removed if empty.
- Class `bz` (identity NOT READ) within 10 blocks is pulled the same way (no grab).

NBT: as above. Ring "active" bits live on the ring stacks, not the bag.

## Destruction catalyst (`ItemCatalystStone`)

Id `equivalent_rust_2:destruction_catalyst`. `ItemEECharged` with maxCharge **3** (charge levels 0-3; the charge level sets the size `s = (chargeLevel + 1)^2`: 1, 4, 9, 16).
Stack: bar and sprite from base.

Block break (`onItemUse`-style `a(stack, player, world, x, y, z, side)`, the server only; client plays `ee.sound.destruct` volume 0.5 pitch 1.0 first):
- Cooldown: NBT `cooldown`; if > 0 return false. On use `cooldown = 5`. Passive tick (`doPassive`) decrements it by 1.
- Clears the droplist (`cleanDroplist`).
- The `side` (l) picks the direction. Each side loops a box of `s` deep, 3x3 wide (x -1..1, z -1..1; the other axis pair as noted), starting at the clicked block (originX/Y/Z = clicked position):
  - side 0 (-Y): y = 0 down to -(s-1), box 3x3 in x,z.
  - side 1 (+Y): y = 0 up to s-1.
  - side 2 (-Z): z = 0 to s-1 (+Z), box in x,y.
  - side 3 (+Z): z = 0 down to -(s-1).
  - side 4 (-X): x = 0 to s-1 (+X), box in z,y.
  - side 5 (+X): x = 0 down to -(s-1).
  (These are the loops as written: the depth goes into the block, from the clicked block's face.)
- Each block in the box: when fuel is empty (`fuelRemaining < 1`), `ConsumeReagent(stack, player, false)` (see items.md fuel order). When fuel > 0 after that, `breakBlock`.
- `breakBlock(stack, world, x, y, z)`: id = block id, meta. If the block exists and is not air and its hardness is 0.0 to 10.0 (inclusive; not -1, so unbreakable blocks are kept): add each `getBlockDropped` stack to the droplist, `fuelRemaining -= 1`, set the block to air (id 0, no drop), and with chance 1/8 each: `largesmoke` and `explode` particles at the block.
- After the box: `ejectDropList(world, stack, x, y, z)` (the loot ball at the clicked block).

Release (`doRelease`, the Release key, server only; the client plays the sound first): same as above, but the origin is the player's block (floor of x, y + eye offset `player.I()`, z) and the direction is `EEBase.direction(player)`, a value 0-5 of the look direction (0 = -Y, 1 = +Y, 2 = +Z, 3 = -Z, 4 = -X, 5 = +X as written in the loops). Uses the same cooldown (5), `player.ax()` (swing), box and `ejectDropList` at the player's position.
- The release box for each direction is the same shape as the right-click one above, with the loop ranges shown in the Java (the origin for the release is at y - 2 for the -Y case: loops start at y = -2 and run to -(s+1), and at y = 2 to s+1 for +Y; the same offset idea for the other sides).

Left click and extra: empty. Toggle and charge: empty. `canActivate()` false (no active bit).

Sound: `ee.sound.destruct` (0.5, 1.0) on use and release.

## Hyperkinetic lens (`ItemHyperkineticLens`) and projectile (`EntityHyperkinesis`)

Lens: id `equivalent_rust_2:hyperkinetic_lens`, `ItemEECharged` with maxCharge **3**.
- Use (right click, `a(stack, world, player)`): sound `ee.sound.wall` (volume 1.0, pitch 1.0) first; server only: `doBreak`.
- Release key (`doRelease`): sound `ee.sound.wall`; server only: `doBreak`.
- Left click (`doLeftClick`): server only: `doBreak`.
- Block click (`a(stack, player, world, ...)`) returns false (no block action).
- `doBreak`: cost = 1; +1 if chargeLevel > 0; +2 if chargeLevel > 1; +2 more if chargeLevel > 2. Spawns `EntityHyperkinesis(world, player, chargeLevel, cost)`. Cost levels: charge 0 = 1, charge 1 = 2, charge 2 = 4, charge 3 = 6.
- `EntityHyperkinesis(world, player, power, cost)`: power = chargeLevel (0-3), cost as above.

Projectile (`EntityHyperkinesis extends nn`, Render `RenderHyperkinesis`, `MinecraftForge.registerEntity(..., 151, 300, 2, true)`):
- Spawned at the player's eye (x, y + eye offset `player.I()`, z), offset 0.16 back along the yaw and 0.1 down. Size 0.5 x 0.5.
- Initial velocity: the look vector (yaw u, pitch v) times speed 1.991 (`calcVelo`, normalised, times f = 1.991, f1 = 1.0).
- Field `g = 10.0` set in the constructor (meaning NOT identified), `J = 0` (size field, set to 0 after spawn).
- Tick (`J_`): if the world is server and the owner (player) is gone: removed. While `inGround`: stops when the block at the stuck tile changes; else velocity is scaled by random 0-0.2 on each axis. Each tick, rotation follows velocity, smoothed 0.2 per tick.
- When `g_()` (in water/lava, the fluid check): 4 smoke particles per tick (`smoke`, motion = velocity * -0.25), sound `random.fizz` (volume 1.0, pitch 1.2 / (rand*0.2 + 0.9)), and the entity is removed.
- Hit (tick, from `ticksInAir >= 3`): ray from the last position to the next (block ray uses static `grab` as the liquid flag, default false). Entity hit: living entities (`l_()`) with `ticksInAir >= 2`, box grown by 0.3, nearest wins; if an entity was hit it replaces the block hit.
- On any hit: if a player (`yw`) is within a box of 2 + power on each axis around the hit point, the projectile fizzes (4 smoke, `random.fizz`) and is removed with no explosion.
- Else: `ConsumeReagent(true)` (below); if it succeeds, `explode()`. Then removed. No fuel = removed with no explosion.
- `ConsumeReagent(flag)` (server only), first match wins, `cost` = the lens cost: Klein star points `cost * 384`; `yr.aT` x cost; `yr.M` x (cost * 2); coal meta 0 x (cost * 3); `yr.aC` x (cost * 6); coal meta 1 x (cost * 12). Note: this order and amounts differ from the stone's fuel list in items.md.
- `explode()`: strength f = 1 + 2 * (power / 3.0), `Combustion(world, null, x, y, z, f)`, `doExplosionA()`, `doExplosionB(true)`.
- NBT: nothing saved (`a`/`b` NBT methods are empty).

## Catalytic lens (`ItemHyperCatalyst`)

Id `equivalent_rust_2:catalytic_lens`. `ItemEECharged` with maxCharge **7** (charge 0-7).
- Use (`a(stack, player, world, x, y, z, side)`, block click): client false. Cooldown > 0: false. Else cooldown = 5, sound `ee.sound.destruct` (0.5, 1.0), droplist cleared, then the same box rule as the destruction catalyst with `s = (chargeLevel + 1)^2` (side 0-5 loops as in `ItemCatalystStone`), `breakBlock` per block, then `ejectDropList`. NOT CHECKED: this is the body of `ItemHyperCatalyst#a` lines 155-200 and onward (the rest of the side loops are the same shape); the box and break rules are read in full only for the stone.
- Release key (`doBreak2`): cooldown check (5 ticks), `player.ax()`, droplist cleared, origin = player position (floor of x, y + eye offset, z), direction `EEBase.direction(player)` 0-5 with the loop ranges as written (sides 0-5 in `ItemCatalystStone`'s release shape, with the origin offset -2 / +2 on Y), `ejectDropList` at the player.
- `doBreak` (projectile): cost = 1, +1 if charge > 2, +1 if charge > 4, +1 if charge > 6. Spawns `EntityHyperkinesis(world, player, (charge + 1) / 2, cost)` (power 0-4 from charge 0-7). Cost values: charge 0-2 = 1, 3-4 = 2, 5-6 = 3, 7 = 4.
- Other key actions: Left click, Extra, Toggle, Charge: NOT READ beyond the stone-shared base. `canActivate` not overridden here (check in base: NOT READ).
- Lines 200-355 (the remaining side loops of the use and release code and the `ConsumeReagent` pass-through): NOT READ.

## Philosopher's essence (`EntityPhilosopherEssence`, spawned by the stone's release key)

Spawned by `ItemPhilosopherStone#doRelease` with `chargeLevel` (0-4) as field `chargeLevel`. Same flight as the hyperkinetic projectile (speed 1.991, `g = 10.0` field, eye spawn offset), but it lives up to 120 ticks (`ticksInAir >= 120` removes it), and it has no fizzle-on-player check.
- Hit test from `ticksInAir >= 3`: ray (liquid flag static `grab`), entities (`l_()`) with box grown 0.3, nearest wins.
- Entity hit: `transmuteMob(entity)`, then removed.
- Block hit: if the block has a `TilePedestal` tile entity: `activate(owner)` (if the owner exists), removed. Any other block: removed, nothing else.
- Liquids/water: the same fizzle as the hyperkinetic one when in liquid (`g_()`).

`transmuteMob(entity)`: roll `chance = random(0..99)`.
- Neutral (`EEBase#isNeutralEntity`): if entity is class `q` -> becomes class `tl` (the golem path). If entity is `tl`: nothing. Otherwise the first band that applies, skipping a band if the entity is already that class (the chain falls through to the next band that the roll also passes):
  - < 10: `yo`
  - < 30: `rd`
  - < 50: `un`
  - < 70: `qr`
  - < 90: `cu`, with colour set to random 0-15
  - < 94: `ed`
  - < 97: `of`
  - < 100: `uo`
- Hostile (`EEBase#isHostileEntity`), split on the world's flag `this.k.t.d` (peaceful-world check; name NOT identified):
  - flag false: < 15 `yd`; < 30 `xr`; < 45 `cb`; < 60 `ajg`; < 75 `aja` (slime, size `1 << random(3)`, i.e. 1, 2 or 4); < 90 `jg`; < 100 `fn`.
  - flag true: < 50 `alt`; < 80 `ui`; < 95 `aic`; < 100 `adg`.
- Other entities: no change.
- Cost: `glowstoneRequired` = 1, except `tl` (iron golem): round((4 * EMC(pb.ai) + EMC(pb.ba) - (2 * EMC(pb.aS) + EMC(pb.ba))) / EMC(yr.aT)). Letters NOT identified (`pb.ai`, `pb.ba`, `pb.aS`).
- `ConsumeGlowstone(n, true)`, first match: Klein star points 384 x n; `yr.aT` x n; `yr.M` x 2n; coal meta 0 x 6n; `yr.aC` x 12n; coal meta 1 x 24n (last one with the message flag).
- On success: the new mob at the old position, old entity removed, sound `ee.sound.transmute` (1.0, 1.2 / (rand*0.2+0.9)), 4 `largesmoke` particles (motion y 0.1), spawned.
- No success: nothing (the essence is still removed by the hit).
- `ConsumeRedstone(n, flag)` exists but is not called in the paths read: NOT READ for callers.

Class letters (`yo`, `rd`, `un`, `qr`, `cu`, `ed`, `of`, `uo`, `yd`, `xr`, `cb`, `ajg`, `aja`, `jg`, `fn`, `alt`, `ui`, `aic`, `adg`, `tl`, `q`): the 1.2.5 entity class names are NOT in this directory; map each to its vanilla mob by the Java's own `isNeutral`/`isHostile` lists (`EEBase` lines 1170-1196) and the constructor it calls. Not identified here.

## Covalence repair recipe (`EEMaps#AddRepairRecipe`)

`AddRepairRecipe(in, dusts)`, called from `EEAddonIC2` (lines 61-85: treetap, rubber boots, bronze tools, wrench, cutter) and `EEAddonRP2` (ruby/emerald/sapphire pickaxes, axes, etc.):
- Output = a copy of the damaged item `in` with damage set to 0 (fully repaired, the same item).
- Shapeless recipe: every dust in `dusts` (in order), then the damaged item itself. Each dust is a covalence dust: `EEMaps.lcov()` (low covalence) or `EEMaps.mcov()` (medium; the bronze pickaxe, axe and sword use 3, 3 and 2 of them; shovel 1; hoe 2; boots 4; wrench 1; cutter 1).
- No other rule: no EMC, no damage math in the recipe. The damaged item is consumed, the repaired copy is returned.

## Alchemical tome (`alchemyTome`)

Id `equivalent_rust_2:alchemical_tome`, class `ItemStackable` (not a charged item), name "Alchemical Tome" (`EEItem` 155, 229). `EEBase#addPlayerTome(player)` (line 649) pushes the tome data (`mapdata.pushTome()`); the body of `addPlayerTome` and `pushTome` is NOT READ.

## Mercurial eye (`ItemMercurialEye`, partial)

Id `equivalent_rust_2:mercurial_eye`. `ItemEECharged`, maxCharge **4**. Extra key / `doAlternate` -> `doExtra` opens `GuiIds.MERCURIAL_EYE` (`GuiMercurial` with `ContainerMercurial`, the eye's inventory from `MercurialEyeData`; slot 0 = a Klein star, slot 1 = the target block stack).
- Block use (`a(stack, player, world, x, y, z, side)`): sound `ee.sound.wall` (0.8, 0.8 / (rand*0.4+0.8)) first; server only. Needs: eye slot 0 a Klein star (`isKleinStar`), eye slot 1 a block with EMC > 0 and id < 256 (`pb.m.length`), both not tile-entity blocks except the `EEBlock.eeStone` meta <= 7 case (the check in lines 153-171 as written).
- Points cost: `ConsumeTransmuteReagent`: cost = EMC(clicked block) - EMC(target). Allowed when the Klein points >= cost; a negative cost (gain) is refused if points - cost would exceed the star's max. Points are then reduced by cost (`decKleinStarPoints`, floored at 0).
- Side offsets for the placed block (lines 176-226): `pb.aS` (the transmute block) shifts the target; `EEBase#getBuildMode == 1` shifts the target one block out of the clicked face (side 0 -Y, 1 +Y, 2 -Z, 3 +Z, 4 -X, 5 +X). The area (`xMin..yMax`) and the rest of the placement loop (lines 228 on): NOT READ.
- Air use / `ConsumeReagent(player, id, meta, eye)`: takes EMC(id, meta) from slot 0 points (0 for unknown ids).
- Window: `GuiMercurial` layout and `ContainerMercurial` slots: NOT READ beyond the two slots above.

## Portable crafting window (`GuiIds.PORT_CRAFTING`)

Opened by the Extra key of the philosopher's stone's `doAlternate` path (`EEBase`, `EEGuiHandler` line 50 `new GuiPortableCrafting(player.ap)`). `ContainerPortableCrafting extends dd` (container, the player inventory with a 3x3 craft grid), `GuiPortableCrafting extends gb`. Slot layout, grid size and texture: NOT READ (the files were located, not read).

## Alchemy bag GUI and container: NOT READ

`GuiIds.ALCH_BAG` opens from `ItemAlchemyBag` (above). `EEGuiHandler` line 44 builds the `AlchemyBagData` for the stack. The container and GUI classes (texture, slot count, slot positions) were not located in this pass: NOT READ. The bag data slot count (104 in the data, slot 103 overflow) is read.

## Colour of each alchemical bag (damage 0-15): NOT READ

No `addName` for the 16 bags was found in this pass. Write the colour names from the lang/`addName` list (NOT READ).

