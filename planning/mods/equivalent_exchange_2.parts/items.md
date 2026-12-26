# Equivalent Rust 2 (1.2.5): items

Source: `assets/decompiled/EE2ClientV1.4.6.5`. Obfuscated names: the item and block fields are 1.2.5 letters. Ids of the port: `equivalent_rust_2:<snake_name>`.

## Letter table (1.2.5 obfuscation, as used in these sections)

Classes:
- `aan` = ItemStack. `a` stackSize, `c` itemID, `d` NBT tag. `a()` getItem, `i()` getItemDamage, `j()` getMaxDamage, `b(int)` setItemDamage, `c()` getMaxStackSize, `d(ady)` setTagCompound, `k()` copy, `a(aan)` same item and damage (?), `e()` damageable (?), `aan.a(ady)` load from NBT.
- `yr` = Item. `bR` maxStackSize, `g(int)` setMaxDamage (?). `yr.m`, `yr.M`, `yr.aC`, `yr.aT` are vanilla items (identities: see fuel section, (?)).
- `pb` = BlockTorch base. `pb.bd` = a block item used as fuel (identity (?)).
- `yw` = EntityPlayer. `k` worldObj, `ap` inventory, `av()` held item, `V()` isSneaking (?).
- `xd` = World. `F` isRemote (client).
- `nn` = Entity, `acq` = EntityLiving, `ady` = NBTTagCompound (`c(String)` hasKey, `n(String)` tag list, `a(String, x)` set), `no` = NBTTagList, `aak` = InventoryPlayer, `afu` = KeyBinding (`d` keyCode), `lg` = Packet, `fq` = EntityItem, `rt` = EntityFX, `um` = Render, `aar` = TileEntitySpecialRenderer, `kw` = TileEntity, `agy` = Block, `vd` = ItemBlock, `ql` = ItemArmor, `yu` = Slot.

Unsure: `e()`, `a(aan)`, `V()`, `yr.m` identity, `pb.bd` identity. Each is marked (?) where it is used.

Shared helpers (`EEBase`, static): `ConsumeReagent`, `Consume`, `consumeKleinStarPoint`, `doCharge`, `doRelease`, `doToggle`, `doAlternate`, `doLeftClick`, `isKeyDown*`.

## Common base: ItemEECharged (`ee\ItemEECharged.java`)

Every chargeable item extends it. Subclasses set `maxCharge` (the constructor's second argument, 0 = no charge) and override `canActivate()` / `canActivate2()` (default false), plus the actions below.

### Durability is the energy bar

- Constructor: `bR = 1` (stack size 1). If maxCharge == 0: setMaxDamage(0) (no bar).
  Otherwise setMaxDamage( (10 * maxCharge + 1 + k) << k ), where k = 2 if canActivate2, else 1 if canActivate, else 0.
  Then `weaponDamage = 1`. (Constructor)
- The item's damage value (`i()`) is the amount used. The bar is full at max damage. Stored charge is `chargeLevel*10 + chargeTicks`, shifted left by k, and the flag bits sit in the low k bits:
  damage = maxDamage - ((chargeLevel*10 + chargeTicks) << k) - flags. (`doChargeTick`, `doUncharge`)
- Flag bits: bit value 1 = `active` (only if canActivate), bit value 2 = `active2` (only if canActivate2). (`doChargeTick`)
- NBT (shorts/bools): `chargeLevel`, `chargeTicks` (0-9), `chargeGoal`, `fuelRemaining`, booleans `active`, `active2`, and the NBT list `droplist`.

### Charging (each tick, inventory or hotbar)

- `onUpdate` (`a(aan, xd, nn, int, boolean)`): if the holder is a player and maxCharge != 0, run `doChargeTick`. This runs for any slot the item is in, not only the held one. (`a(...)`)
- `doChargeTick`:
  1. If chargeLevel < chargeGoal: if chargeTicks < 10, chargeTicks += 1 and play `ee.sound.chargetick` (volume 1.0, pitch 0.5 + (maxDamage - damage) / maxDamage). Else chargeTicks = 0, chargeLevel += 1 and play `ee.sound.flash` (same pitch).
  2. Set damage = maxDamage - ((chargeLevel*10 + chargeTicks) << k).
  3. If canActivate: set bit 1 to match `active` (add 1 if active and bit clear, subtract 1 if not active and bit set). If canActivate2: same for bit 2 with `active2`.
- Charge goal: `doCharge(item, world, player)` raises chargeGoal by 1 while chargeLevel < maxCharge and chargeGoal < maxCharge. (`EEBase#doCharge`)

### Uncharging (sneak + charge key)

- `EEBase#doCharge`: if the player is sneaking (`V()`, (?)) and holds an ItemEECharged, call `doUncharge` instead of charging.
- `doUncharge`: chargeLevel -= 1 (not below 0). If chargeGoal > chargeLevel, chargeGoal = chargeLevel. chargeTicks = 0. Damage = maxDamage - ((chargeLevel*10 + chargeTicks) << (k + flag1 + 2*flag2)), where flag1 = active, flag2 = active2 (the shift is the sum, as written in the Java). Sound `ee.sound.break` (volume 0.5, pitch 0.5 + chargeLevel / (maxDamage / 10), integer division).
- `resetCharge(item, world, player, flag)`: if the stack is damageable (?), plays `ee.sound.break` (volume 0.5, pitch 1.0) when flag, and sets damage 0.

### Toggles

- `doToggle` (key Toggle): if the held item is ItemEECharged, call its `doToggle`. Base behaviour:
  - If active: damage -= 1, active = false, sound `ee.sound.break` (volume 0.8, pitch 1 / (rand * 0.4 + 0.8)).
  - Else: damage += 1, active = true, sound `ee.sound.heal` (same volume and pitch).
- `doToggle2`: same with damage +/- 2, key `active2`.
- If the held item is not charged and no item: toggles the armour movement effect instead, with a 20-tick cooldown (`EEBase#doToggle`; armour, not covered here).

### Key actions (`EEBase`, called from `mod_EE#handleControls` every client tick; press = edge, not held)

Key ids sent to the server (`KeyPressedPacket`, `EEProxy.handleControl`, the server handler is empty in `EEProxy`): 0 EXTRA, 1 CHARGE, 2 TOGGLE, 3 RELEASE, 4 LEFT_CLICK, 5 JUMP, 6 SNEAK. Keys are only read when no GUI is open (`mc.s == null`).
- Charge: `doCharge` (see Charging and Uncharging). Config key `ChargeKey`, name "Charge Item".
- Release: `doRelease`: held ItemEECharged -> its `doRelease`, else armour helmet check. Config `ReleaseKey`, name "Release Charge".
- Toggle: `doToggle` (see Toggles). Config `ToggleKey`, name "Toggle Active".
- Extra: `doAlternate`: held ItemEECharged -> its `doAlternate`, else armour check. Config `ExtraKey`, name "Extra Function". Default key values: not read (`EEConfigurationManager`, NOT READ).
- Left click: `doLeftClick`: held ItemEECharged -> its `doLeftClick`. Uses mouse button 0.
- Jump and sneak: armour only (not covered).
- The base class's `doPassive`, `doActive`, `doHeld`, `doRelease`, `doAlternate`, `doLeftClick` are empty. Subclasses override them.

### Fuel (`ConsumeReagent`, `EEBase#ConsumeReagent`)

`fuelRemaining` is a short on the stack. `ConsumeReagent(stack, player, flag)` adds fuel by taking the first match in this order (each option takes exactly 1 item, or 32 Klein points):
1. Klein star points: `consumeKleinStarPoint(player, 32)` takes 32 points from the first Klein star in the inventory that has them. Adds **4**.
2. Aeternalis fuel (`EEItem.aeternalisFuel`), 1 item. Adds **1024**.
3. Mobius fuel (`EEItem.mobiusFuel`), 1 item. Adds **256**.
4. `pb.bd` 1 item (identity (?)). Adds **192**.
5. Alchemical coal (`EEItem.alchemicalCoal`), 1 item. Adds **64**.
6. `yr.aT` 1 item (identity (?)). Adds **48**.
7. `yr.M` 1 item (identity (?)). Adds **24**.
8. `yr.m` meta 0, 1 item (identity (?)). Adds **16**. Flag: the failure message is sent.
9. `yr.aC` 1 item (identity (?)). Adds **8**. Flag: message.
10. `yr.m` meta 1, 1 item (identity (?)). Adds **4**. Flag: message.
`Consume(stack, player, flag)`: sums matching stacks (or any damage if the stack's damage is -1); if the total is short, returns false (and sends `item.cast.outofreagents` when flag). Otherwise it removes items from the inventory, first stacks first.
Nothing is added when nothing matches. The fuel is not turned into charge here; subclasses call this when they need it.

### Loot ball (droplist)

- `ejectDropList(world, stack, x, y, z)`: if the stack's NBT `droplist` has any items, a new `EEItem.lootBall` stack is made, the drops are merged into it, then it is dropped as an EntityItem at (x, y+0.5, z) with pickup delay 10, velocity random (x and z ±0.1, y 0.2) with a small random offset, and the droplist is cleared. Used by the subclasses with an inventory.
- `addToDroplist(stack, drop)`: merges `drop` into the NBT list `droplist`, stacking to each item's max stack size, then adds the rest as new entries. The list is re-sorted first (`sortArrayList`).

### Fixed by the base class

- `getMaxCharge()`: the constructor's second argument.
- `isItemOut(stack, player)`: the item is the player's current held item (`EEBase.isCurrentItem`).
- `isItemEquipped(stack, player)`: the item is on the quickbar (`EEBase.isOnQuickBar`).
- `a(entity)` (damage vs entity): `weaponDamage` = 1 for all charged items, unless a subclass changes it.
- `onItemUseFirst`: returns false.
- The hotbar and inventory "passive" effect is the `doPassive` override; the base is empty.

## Philosopher's stone (`ee\ItemPhilosopherStone.java`)

Charged item: maxCharge **4** (so chargeLevel 0-4). Ids: `equivalent_rust_2:philosophers_stone`.
Block letters used below: `pb.v`=V, `pb.u`=U (the "dirt pair"), `pb.bb`, `pb.w`, `pb.M`, `pb.E`, `pb.Q`, `pb.F`, `pb.Y`, `pb.X`, `pb.y`, `pb.t`, `pb.ba`, `pb.br`, `pb.J`, `pb.K`, `pb.aS`, `pb.aT`, `pb.ap`; `qk.ae`/`qk.ad`/`qk.ag`/`qk.af` (other class). Identities of these letters: NOT READ (block letter table of 1.2.5 not in this dir). Use the letters in the port's table.

### Right click on a block (`onItemUse`, `a(aan, yw, xd, i, j, k, side)`)

1. Client: nothing. Cooldown > 0: nothing. Else cooldown = 10 ticks.
2. Swing arm. Sound `ee.sound.transmute` (volume 0.6, pitch 1.0).
3. If the clicked block is `pb.aS` and side == 1, the target moves down one block (j -= 1).
4. Origin = block at target. If origin is `pb.J` or `pb.K` (tree blocks), run the **tree** rule (below). Otherwise run the **area** rule with origin and p = chargeLevel.

Area rule (mode from `transmode`, see Toggle). Side numbers: 0 -Y, 1 +Y, 2 -Z, 3 +Z, 4 -X, 5 +X. The depth runs into the clicked block's face: side 4 goes +X, side 5 goes -X, side 0 goes +Y, side 1 goes -Y, side 2 goes +Z, side 3 goes -Z.
- Mode 0 "cube": lateral axes ±p; depth 0..2p into the block. Box (2p+1)^3 (charge 0 = 1 block).
- Mode 1 "line": the two lateral axes ±1 (a 3x3); depth 0..p*p into the block. Charge 0 gives 3x3 (9 blocks), charge 1 gives 3x3x2, charge 2 gives 3x3x5, charge 3 gives 3x3x10, charge 4 gives 3x3x17.
- Mode 2 "panel": one layer (no depth) perpendicular to the face; lateral ±p on both lateral axes. (2p+1)^2 (charge 0 = 1 block).
Each block in the area goes to `doTransmute(x, y, z, originId, player)` (below).

`doTransmute` (`doTransmute`):
- If the block there != origin: if origin is V or U and the block is not V or U, skip. If origin is not V and not U, skip. So only the V/U group mixes with itself. (Origin not in V/U with a different block: skip.)
- If the block is neither V nor U (chain, the block's id decides; the first matching rule wins):
  - `bb` -> `w`. Smoke 1 in 8.
  - `M`: sneak -> `E`; no sneak: nothing. Smoke 1 in 8.
  - `w`: client -> `bb`. Sneak -> `U` if the block above is air, else `V`. No sneak -> `t`. Smoke 1 in 8.
  - `E`: sneak -> `w`. No sneak: if above is `Y` with meta 0, the above block becomes `X` meta 1 and this becomes `U`; if above is air -> `U`; else -> `V`. Smoke 1 in 8.
  - `Q` -> `F`. `F` -> `Q`. Smoke 1 in 8.
  - `Y` meta 0 -> `X` meta 1, and the block below becomes `U`. Smoke 1 in 8.
  - `X` meta 1 -> `Y` meta 0, and the block below becomes `E`. Smoke 1 in 8.
  - `t`: sneak -> `U` if above air, else `V`; no sneak -> `w`. Smoke 1 in 8.
  - `y`: keeps the id; meta becomes 0 if meta&3 == 2, else 1. Smoke 1 in 8.
  - `ba` <-> `br` (each to the other). Smoke 1 in 8.
  - `qk.ae` <-> `qk.ad`; `qk.ag` <-> `qk.af` (each to the other). Smoke 1 in 8.
- If the block is V or U (the group): sneak -> `w`. No sneak: if above is `X` meta 1, that above becomes `Y` meta 0; then the block becomes `E`. Smoke 1 in 8.
- Smoke: `largesmoke` at (x, y+1, z), 1 in 8 chance per changed block (not on every branch).

So the direct table (no sneak unless noted):
- bb -> w
- w -> t (sneak: U or V by the block above)
- t -> w (sneak: U or V by above air)
- E -> U (above air) / V (above solid) (sneak: w)
- U or V -> E (sneak: w)
- M (sneak only) -> E
- Q <-> F
- Y(meta 0) -> X(meta 1), below becomes U
- X(meta 1) -> Y(meta 0), below becomes E
- ba <-> br
- qk.ae <-> qk.ad; qk.ag <-> qk.af
- y: meta cycle (2 -> 0, else -> 1)

Tree rule (origin `pb.J` or `pb.K`): meta = meta&3 of the clicked block; new = 0->1, 1->2, 2->0 (3 -> 0). The clicked block's meta is set to new (full meta replaced). The neighbour search loops only test the offset (0,0,0), so only the clicked block changes; the recursion stops at once. Written as-is.

### Left click
- `doLeftClick`: empty.

### Hold release (`doRelease`)
- Swing arm. Sound `ee.sound.transmute` (volume 0.6, pitch 1.0).
- Server only: spawns `EntityPhilosopherEssence(world, player, chargeLevel)`. Its behaviour (mob changes): NOT READ.

### Extra (`doAlternate`)
- Opens GUI `GuiIds.PORT_CRAFTING` (the portable crafting window, `ContainerPortableCrafting`/`GuiPortableCrafting`). Not read.

### Toggle (`doToggle`, replaces the base charge toggle)
- Cycles the NBT int `transmode` (default 0): 0 -> 1 -> 2 -> 0.
- Chat message: "Philosopher Stone transmuting in a cube." (mode 0), "in a line." (mode 1), "in a panel." (mode 2).

### Air click (`onItemRightClick`, `a(aan, xd, yw)`)
- Client or cooldown > 0: nothing. Else cooldown = 10.
- Ray trace 5 blocks from the eyes. If it hits a block, its material must be `acn.g` or `acn.h`, else nothing.
- Area: cube of radius = chargeLevel around the hit block, only blocks with the same material as the hit block.
  - Material `g`: if the block above is air, set this to `pb.aT`. Smoke 1 in 8.
  - Material `h` with meta 0 and air above: set to `pb.ap`. Smoke 1 in 8.
  (Material and letter identities: NOT READ.)

### Cooldown and ticks
- Inventory tick (`a(aan, xd, nn, int, boolean)`): cooldown -= 1 while > 0 (NBT short `cooldown`), then the base charge tick.
- Cooldown is 10 ticks after each transmute and after each air click.
- The transmute on right click also needs `doTransmute` on the server only (client returns early).

### EMC, sounds, damage, sprite
- No EMC cost is taken in this class. The charge is the only energy (durability bar, see base).
- Sounds: `ee.sound.transmute` (0.6 volume, 1.0 pitch), plus the base charge and break sounds.
- Damage/sprite changes when active: not in this class (no active flag; toggle is the transmute mode).

### Not read here
- Block letter identities (1.2.5 Block table): NOT READ.
- `EntityPhilosopherEssence` (mob changes): NOT READ.
- `ContainerPortableCrafting` and `GuiPortableCrafting` (the crafting window): NOT READ.
- `EEMaps` (transmutation EMC values for the stone table): NOT READ.
- Right click on block also uses EEProxy.isClient (server only).

