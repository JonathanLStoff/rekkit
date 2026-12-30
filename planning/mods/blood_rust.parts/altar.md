# Blood Magic 1.3.3-17 (1.7.10): altar slice

Source: BloodMagic-1.7.10-1.3.3-17 decompiled Java, package WayofTime.alchemicalWizardry. Every number below is read from the named method. Anything not read is marked "not read".

## BLOOD ALTAR

### Block and tile entity
- Block: `common/block/BlockAltar.java` (BlockAltar, ModBlocks.blockAltar). Tile entity: `common/tileEntity/TEAltar.java` (TEAltar, implements IFluidTank, IFluidHandler, IBloodAltar). Inventory size 1 (slot 0).
- Right-click (`BlockAltar#func_149727_a`): sneaking players do nothing. Empty slot + held item: the held item (count 1) goes into slot 0 and `startCycle` runs. Empty hand + filled slot: the slot item goes to the player and the altar goes to `setActive`. Divination sigil or seer sigil held (or inside a sigil of holding): shows chat info (`sendChatInfoToPlayer` / `sendMoreChatInfoToPlayer`). An IAltarManipulator item returns false (passes to the item).
- Tier 1 is the bare altar. No runes needed.

### Tiers and multiblock (`common/bloodAltarUpgrade/UpgradedAltars.java`)
- `UpgradedAltars#isAltarValid`: tests tiers 6, 5, 4, 3, 2 from the highest down; the first valid layout is the tier. If none passes, tier 1.
- `UpgradedAltars#checkAltarIsValid` and `UpgradedAltars#loadAltars` define each tier's list. Offsets are (x, y, z) from the altar block. Each tier list includes all lower-tier entries except tier 2, which is its own list (tier 3 list already contains the tier 2 ring).
- Tier 2 (secondTierAltar, 8 entries): blood rune at y=-1 on the 8 cells around the centre (3x3 ring minus centre). Four edge-middle cells (0,-1,-1), (-1,-1,0), (1,-1,0), (0,-1,1) are upgrade slots.
- Tier 3 (thirdTierAltar, 28 upgrade slots):
  - Blood rune on all 8 ring cells at y=-1 (all upgrade slots).
  - Pillar (any block but air) at (±3,-1,±3) and (±3,0,±3): 8 entries, see note.
  - Glowstone at (±3,1,±3): 4 entries. Glowstone block (or IAltarComponent GLOWSTONE) passes.
  - Blood rune at y=-2: for i=-2..2 on x=3, x=-3, z=3, z=-3: 20 runes, all upgrade slots.
- Tier 4 (fourthTierAltar): tier 3 list plus:
  - Blood rune at y=-3: for i=-3..3 on x=±5 and z=±5: 28 runes, all upgrade slots.
  - Pillar (any block but air) at (±5, y, ±5) for y=-2..1: 16 entries.
  - Large bloodstone brick at (±5,2,±5): 4 entries (BloodStoneBrick, LargeBloodStoneBrick or IAltarComponent BLOODSTONE passes).
  - Upgrade slots at tier 4: 28 + 28 = 56.
- Tier 5 (fifthTierAltar): tier 4 list plus:
  - Beacon (Blocks beacon) at (±8,-3,±8): 4 entries (BlockBeacon or IAltarComponent BEACON passes).
  - Blood rune at y=-4: for i=-6..6 on x=±8 and z=±8: 52 runes, all upgrade slots.
  - Upgrade slots at tier 5: 56 + 52 = 108.
- Tier 6 (sixthTierAltar): tier 5 list plus:
  - Pillar (any block but air) at (±11, y, ±11) for y=-4..2: 28 entries.
  - Crystal block (ModBlocks.blockCrystal, BlockCrystal or IAltarComponent CRYSTAL) at (±11,3,±11): 4 entries.
  - Blood rune at y=-5: for i=-9..9 on x=±11 and z=±11: 76 runes, all upgrade slots.
  - Upgrade slots at tier 6: 108 + 76 = 184.
- Pillar entries: the Java lists stone bricks (`field_150417_aV`) and `checkAltarIsValid` accepts every other block too, as long as the cell is not air (`func_147437_c` is isAirBlock). A pillar block missing breaks the tier.
- Blood rune entries (`checkRuneSpecials`): accept any `BloodRune` block (any meta) or IAltarComponent with type BLOODRUNE. Meta is not checked for tier validity. Chisel compat path exists (not read: CompatChecks).

### Rune effects (`common/block/BloodRune.java`)
- Meta is the rune type. `BloodRune#getRuneEffect` maps: meta 0 blank (effect 0, no upgrade); meta 1 altar capacity (effect 5); meta 2 dislocation (6); meta 3 orb capacity (7); meta 4 better capacity (8); meta 5 acceleration (9). Any other meta is effect 0.
- Upgrade counting (`UpgradedAltars#getUpgrades`, using only upgrade-slot entries of the tier list). Effects 1 (speed), 2 (efficiency), 3 (sacrifice), 4 (self-sacrifice) are not produced by `BloodRune` meta; they come from other blocks (ModBlocks speedRune, efficiencyRune, runeOfSacrifice, runeOfSelfSacrifice). Those classes were not read.
- A faded rune (IFadedRune) whose tier limit is below the altar tier re-runs `getUpgrades` at the limit tier. IFadedRune implementers: not read.

### Upgrade multipliers (`TEAltar#checkAndSetAltar`, `AltarUpgradeComponent`)
- Tier 1 (no valid higher layout, or getUpgrades null): consumptionMultiplier 0, efficiencyMultiplier 1.0, sacrifice 0, self-sacrifice 0, capacityMultiplier 1.0, orbCapacityMultiplier 1.0, dislocationMultiplier 1.0, acceleration 0, isUpgraded false.
- Tier 2+ with counts: speed S, efficiency E (unused by runes), sacrifice Sa, self-sacrifice Ss, altar-capacity A, dislocation D, orb-capacity O, better-capacity B, acceleration Ac.
  - consumptionMultiplier = 0.2 x S
  - efficiencyMultiplier = 0.85^S
  - sacrificeEfficiencyMultiplier = 0.1 x Sa
  - selfSacrificeEfficiencyMultiplier = 0.1 x Ss
  - capacityMultiplier = 1.0 x 1.1^B + 0.2 x A
  - dislocationMultiplier = 1.2^D
  - orbCapacityMultiplier = 1.0 + 0.02 x O
  - accelerationUpgrades = Ac
- The tier number (upgradeLevel) is the layout tier, not the count.

### Capacity and buffers (`TEAltar` constructor, `checkAndSetAltar`)
- Defaults: capacity 10000 LP (main tank), bufferCapacity 1000 LP for both input and output buffers.
- After `checkAndSetAltar`: capacity = (int)(10000 x capacityMultiplier), bufferCapacity = (int)(1000 x capacityMultiplier). Overfilled amounts are clamped.
- `getCapacity` returns capacity. `getBufferCapacity` returns bufferCapacity. `getTier` returns upgradeLevel.

### Syphon and transfer (`TEAltar#func_145845_h`, `fill`, `drain`)
- Input buffer (fluidInput) fills from outside: `TEAltar#fill(FluidStack, doFill)` accepts only LP fluid, up to bufferCapacity - current. Side fill (`fill(ForgeDirection, ...)`) then calls `startCycle`.
- Every max(20 - accelerationUpgrades, 1) game ticks (`func_145845_h`):
  - syphonMax = (int)(20 x dislocationMultiplier).
  - Input buffer to main tank: min(syphonMax, capacity - main), capped by buffer content.
  - Main tank to output buffer: min(syphonMax, bufferCapacity - output), capped by main content.
- Output buffer drains only via `drain(int, doDrain)` (IFluidHandler drain): drains up to the request. When emptied it is reset to a zero LP stack.
- `sacrificialDaggerCall(amount, isSacrifice)` (`TEAltar#sacrificialDaggerCall`):
  - isSacrifice true (mob dagger, dagger-based sacrifice): main tank += min(capacity - main, (1 + sacrificeEfficiencyMultiplier) x amount).
  - isSacrifice false and lockdownDuration > 0: input buffer += min(bufferCapacity - input, (1 + selfSacrificeEfficiencyMultiplier) x amount).
  - isSacrifice false otherwise (self-sacrifice): main tank += min(capacity - main, (1 + selfSacrificeEfficiencyMultiplier) x amount).
- Lockdown: `lockdownDuration` +20 per tick-check for each player in 15-block range with regeneration level >= 2 (only when config `AlchemicalWizardry.lockdownAltar` is on; default not read). Decrements by 1 each tick.

### Crafting cycle (`TEAltar#startCycle`, `func_145845_h`)
- `startCycle` (every 100 game ticks while active or cooldownAfterCrafting <= 0; and on fill, right-click, sacrifice): calls checkAndSetAltar. If main LP >= 1: when not active, progress resets to 0. If the slot item matches a recipe at upgradeLevel (`AltarRecipeRegistry.isRequiredItemValid`), active = true and copies liquidRequired, canBeFilled, consumptionRate and drainRate from the recipe. Otherwise active = false.
- Per game tick while active and slot non-empty, server side:
  - Crafting recipe (canBeFilled false): if main LP >= 1, take per tick: min(consumptionRate x (1 + consumptionMultiplier) when upgradeLevel >= 2, else consumptionRate, main LP), capped at liquidRequired x stackSize - progress. progress += taken. When progress >= liquidRequired x stackSize: slot = recipe result x stackSize, progress = 0, active = false. The slot is the output as well: no separate output slot.
  - No LP while progress > 0: progress -= int(efficiencyMultiplier x drainRate) per tick (progress never below... not clamped in code; read as written).
  - Orb recipe (canBeFilled true): needs the slot orb to be an IBloodOrb with a non-empty ownerName, otherwise nothing happens. With main LP >= 1, take min(rate as above, main LP) and send it to the owner's soul network (`SoulNetworkHandler#addCurrentEssenceToMaximum(owner, taken, (int)(orb maxEssence x orbCapacityMultiplier))`). Main LP decreases by what was accepted. A full network accepts 0.
- Cooldown: when not active, cooldownAfterCrafting decreases 1 per tick (initial value 500, `requestPauseAfterCrafting` sets it; setter body not read).
- Particles and the 8-burst on completion: cosmetic.
- Empty input: the active branch does nothing while the slot is empty; the next startCycle sets active false.
- Output full: the slot holds one item, so a crafted output sits in the slot until removed; an item that matches no recipe leaves active false.
- Store full: main tank stops at capacity; syphon stops and the input buffer fills up to bufferCapacity, then fill refuses.

### Comparator output (`BlockAltar#func_149736_g`)
- Reads the slot-0 item of the TEAltar. If it is an EnergyBattery: level = min(15, currentEssence x 15 / maxEssence) where currentEssence is the owner's network essence (EnergyBattery#getCurrentEssence) and maxEssence is the orb's base capacity (EnergyBattery#getMaxEssence, unmultiplied). Otherwise 0.
- `TEAltar#getRSPowerOutput` returns 5. Where it is used is not read.

## SOUL NETWORK (`api/soulNetwork/SoulNetworkHandler.java`, `api/soulNetwork/LifeEssenceNetwork.java`)

- Storage: one `LifeEssenceNetwork` world save per owner name, in the server's overworld (dimension 0 save). Fields: currentEssence (int, default 0) and maxOrb (int, default 0). Both saved to NBT.
- Orb tier to capacity (`SoulNetworkHandler#getMaximumForOrbTier`): tier 1 = 5000; 2 = 25000; 3 = 150000; 4 = 1000000; 5 = 10000000; 6 = 30000000; any other value returns 1.
- `getCurrentMaxOrb(owner)`: returns the saved maxOrb (creates the save if missing). `setMaxOrbToMax(owner, tier)`: body not read.
- `addCurrentEssenceToMaximum(owner, added, maximum)` (`SoulNetworkHandler#addCurrentEssenceToMaximum`): posts AddToNetworkEvent (cancel returns 0). If current >= maximum returns 0. Otherwise new = min(maximum, current + added); stored unless the event result is DENY; returns new - current.
- `syphonFromNetwork(owner, dmg)`: all or nothing. If current >= dmg, subtract and return dmg; otherwise return 0.
- `syphonAndDamageFromNetwork(owner, player, dmg)`: plays "random.fizz" on the player (0.5 volume) and syphons. The player takes (dmg - syphoned) as HP damage through `hurtPlayer(player, float)`. Returns true. Client side returns false.
- `syphonAndDamageFromNetwork(ItemStack, player, drain)`: for an item with an owner, posts ItemDrainNetworkEvent; syphons event.drainAmount; if the result is 0 or event.shouldDamage, calls hurtPlayer with event.damageAmount (type of that field: not read). For an item with no owner: syphons from the item's owner tag (none) and hurts the player for the full drain.
- `hurtPlayer(player, int energySyphoned)` (`SoulNetworkHandler#hurtPlayer`): 0 < e < 100 costs 1 HP. e >= 100 costs ceil(e / 100) HP, one HP per step, stopping at death. Creative players take nothing.
- Owner binding (`SoulNetworkHandler#checkAndSetItemPlayer`): an item with a non-empty ownerName is already bound. Otherwise posts ItemBindEvent(player, username, item) and sets ownerName = event.key (username by default). Cancelled: not bound. Also `EnergyItems#checkAndSetItemOwner` (the same behaviour for EnergyItems).
- Blood orb use (`EnergyBattery#func_77659_a`, right click): not bound: bind (fail returns). If the player owns the orb: setMaxOrbToMax(owner, orbLevel). Then addCurrentEssenceToMaximum(owner, 200, getMaxEssence()) and EnergyItems.hurtPlayer(player, 200) (2 HP for 200). Empty-owner orb returns without effect.
- Orb damage (`EnergyBattery#damageItem`): item damage is a durability-style counter; the orb holds no LP itself.

### Orb capacities (`ModItems#init` for the constructor argument, `EnergyBattery` base maxEssence)
- weak_blood_orb: EnergyBattery(5000), orbLevel 1.
- apprentice_blood_orb: ApprenticeBloodOrb(25000), orbLevel per its class (not read; the EnergyBattery constructor sets orbLevel 1 and subclass ctor passes damage only).
- magician_blood_orb: MagicianBloodOrb(150000).
- master_blood_orb: MasterBloodOrb(1000000).
- archmage_blood_orb: ArchmageBloodOrb(10000000).
- transcendent_blood_orb: TranscendentBloodOrb(30000000).
- Note: the orb subclass constructors pass only the capacity (`super(damage)`); their orbLevel values are not read beyond the base constructor, which sets 1. Treat orbLevel per orb as not read.

## SACRIFICE

### Sacrificial knife (`common/items/SacrificialDagger.java`, registry name "sacrificialKnife", field sacrificialDagger)
- Right-click without the "sacrifice" NBT flag (`func_77659_a`): posts SacrificeKnifeUsedEvent(player, true, true, 2). Unless creative: when shouldDrainHealth, the player loses 2 HP (2.0F). When shouldFillAltar is false, stop.
- Then (not a fake player): amount = 20 if the player has the soul fray potion, else 200. `findAndFillAltar` finds an altar in a box x -2..2, z -2..2, y -2..+1 from the player's feet (rounded) and calls `sacrificialDaggerCall(amount, false)` then `startCycle`. Self-sacrifice multiplier applies.
- The 2-HP cost and the altar fill are both skipped for creative players only on the cost; the fill still happens.
- Lethal: if HP <= 0.001, the player dies from the damage source.
- Flagged knife (`setUseForSacrifice`, NBT "sacrifice"): right-click starts item use (`func_77626_a` max use duration not read). On finish (`func_77615_a`) calls `PlayerSacrificeHandler#sacrificePlayerHealth`.
- `isPlayerPreparedForSacrifice`: server only, incense > 0.

### Self-sacrifice with incense (`api/sacrifice/PlayerSacrificeHandler.java`)
- Incense value: `PlayerSacrificeHandler#getPlayerIncense` (APISpellHelper.getCurrentIncense; body not read).
- `sacrificePlayerHealth`: refused if the soul fray potion is active (duration 400 ticks, `soulFrayDuration`). Needs incense >= 0. Needs health > max/10.
  - sacrificedHealth = health - max/10 (HP).
  - LP = (int)(sacrificedHealth x 100 x modifier), modifier = 1 + incense x 0.001 (`scalingOfSacrifice` 0.001).
  - Finds an altar (same box), calls sacrificialDaggerCall(LP, false) and startCycle. If an altar was found: health = max/10, incense = 0, soul fray potion applied for 400 ticks, returns true. No altar: nothing happens.

### Incense (`common/items/ItemIncense.java`, enum EnumIncense; registry "bloodMagicIncenseItem", field itemIncense; our id "incense")
- Five meta items, names Woodash (0), Byrrus (1), Livens (2), Viridis (3), Purpura (4).
- Level ranges (min to max, tick rate, duration): Woodash 0-200, tick rate 1.0, duration 1000; Red 200-600, 1.5, 1000; Blue 600-1200, 3.0, 1000; Green 1200-2000, 4.0, 1000; Purple 2000-3000, 5.0, 1000. The enum names RED, BLUE, GREEN, PURPLE are the colour tiers; the item names above are the item metas.
- How incense value grows and decays per tick: not read (APISpellHelper).

### Dagger of Sacrifice (`common/items/DaggerOfSacrifice.java`, extends EnergyItems; registry "daggerOfSacrifice")
- Hitting a living mob (`func_77644_a`): skipped for fake players, IHoardDemon, child mobs, players, boss mobs (IBossDisplayData), or when health < 0.5 or dead. Amount: default 500; EntityVillager 2000; EntitySlime 150; EntityEnderman 200; EntityAnimal 250.
- IDemon: setDropCrystal(false) and findAndNotifyAltarOfDemon (body not read).
- Then findAndFillAltar(world, mob, amount): altar in the same box (x,z -2..2, y -2..+1 from the mob); sacrificialDaggerCall(amount, true) (mob sacrifice multiplier) then startCycle. If an altar was found: particle burst, mob health set to -1 and killed.
- Mobs with no altar in range survive (returns false, no kill).
- Creative dagger (`CreativeDagger`): not read.

## ALTAR RECIPES (`AlchemicalWizardry#initAltarRecipes`, registry `api/altarRecipeRegistry/AltarRecipeRegistry.java`)

Columns: result (our id) | input | min tier | LP required | consumption/tick | drain/tick | fills orb. Input names: vanilla items are given by their obfuscated field name (field_...) because the names were not resolved; the contract step must map them. ModItems and ModBlocks names are our ids.

| # | Result | Input | Min tier | LP | Consumption | Drain | Fills orb |
|---|---|---|---|---|---|---|---|
| 1 | weak_blood_orb | minecraft:diamond | 1 | 2000 | 2 | 1 | no |
| 2 | apprentice_blood_orb | minecraft:emerald | 2 | 5000 | 5 | 5 | no |
| 3 | magician_blood_orb | minecraft:gold_block | 3 | 25000 | 20 | 20 | no |
| 4 | master_blood_orb | weak_blood_shard | 4 | 40000 | 30 | 50 | no |
| 5 | archmage_blood_orb | demon_blood_shard | 5 | 75000 | 50 | 100 | no |
| 6 | transcendent_blood_orb | block_crystal | 6 | 200000 | 100 | 200 | no |
| 7 | (orb fill) weak_blood_orb | weak_blood_orb | 1 | 0 | 2 | 0 | yes |
| 8 | (orb fill) apprentice_blood_orb | apprentice_blood_orb | 2 | 0 | 5 | 0 | yes |
| 9 | (orb fill) magician_blood_orb | magician_blood_orb | 3 | 0 | 15 | 0 | yes |
| 10 | (orb fill) master_blood_orb | master_blood_orb | 4 | 0 | 25 | 0 | yes |
| 11 | (orb fill) archmage_blood_orb | archmage_blood_orb | 5 | 0 | 50 | 0 | yes |
| 12 | (orb fill) transcendent_blood_orb | transcendent_blood_orb | 6 | 0 | 100 | 0 | yes |
| 13 | teleposition_focus | minecraft:ender_pearl | 4 | 2000 | 10 | 10 | no |
| 14 | enhanced_teleposition_focus | teleposition_focus | 4 | 10000 | 25 | 15 | no |
| 15 | demonic_slate | imbued_slate | 4 | 15000 | 20 | 20 | no |
| 16 | base item meta 27 (ModItems.baseItems) | demonic_slate | 5 | 30000 | 40 | 100 | no |
| 17 | dusk_scribe_tool | minecraft:coal_block | 4 | 2000 | 20 | 10 | no |
| 18 | blood_socket | empty_socket | 3 | 30000 | 40 | 10 | no |
| 19 | earth_scribe_tool | minecraft:obsidian | 3 | 1000 | 5 | 5 | no |
| 20 | water_scribe_tool | minecraft:lapis_block | 3 | 1000 | 5 | 5 | no |
| 21 | blank_spell | minecraft:glass | 2 | 1000 | 5 | 5 | no |
| 22 | blank_slate | minecraft:stone | 1 | 1000 | 5 | 5 | no |
| 23 | activation_crystal | lava_crystal | 3 | 10000 | 20 | 10 | no |
| 24 | fire_scribe_tool | minecraft:magma_cream | 3 | 1000 | 5 | 5 | no |
| 25 | air_scribe_tool | minecraft:ghast_tear | 3 | 1000 | 5 | 5 | no |
| 26 | imbued_slate | reinforced_slate | 3 | 5000 | 15 | 10 | no |
| 27 | dagger_of_sacrifice | minecraft:iron_sword | 2 | 3000 | 5 | 5 | no |
| 28 | alchemy_flask | minecraft:glass_bottle | 2 | 2000 | 5 | 5 | no |
| 29 | reinforced_slate | blank_slate | 2 | 2000 | 5 | 5 | no |
| 30 | bucket_life | minecraft:bucket | 1 | 1000 | 5 | 0 | no |
| 31 | dawn_scribe_tool | minecraft:glowstone | 6 | 20000 | 50 | 35 | no |

- Rows 7-12 are orb fill recipes (result null): the orb is the input and the LP goes into its owner's network. Not a crafting output.
- Registrations counted: 31 calls to registerAltarRecipe / registerAltarOrbRecipe in initAltarRecipes (lines 2678-2710): 25 crafting rows (1-6, 13-31) and 6 orb fills.
- Matching: AltarRecipe#doesRequiredItemMatch: tier >= minTier, same item and meta (ItemStack.isItemEqual). NBT matching only for registerNBTAltarRecipe (not called in initAltarRecipes).
- Crafting output count: result stack size x input stack size; LP required x input stack size (per crafting row).
- Recipes registered outside initAltarRecipes: not read (other agents must check callers of registerAltarRecipe; the `other` pass).
- Vanilla item/block names for the field_ references: not read (name to resolve via contract step).

## Not read in this slice
- Which blocks give speed, efficiency, sacrifice and self-sacrifice rune effects (SpeedRune, EfficiencyRune, RuneOfSacrifice, RuneOfSelfSacrifice) and whether they extend BloodRune.
- IFadedRune implementers.
- setMaxOrbToMax body, EnergyItems.getCurrentEssence, APISpellHelper incense get/set and per-tick incense growth.
- ItemDrainNetworkEvent / ItemBindEvent field types, shouldDamage default.
- Config `lockdownAltar`; `requestPauseAfterCrafting` setter; demon blood details (demons are another agent's).
- TEAltar#func_94041_b (slot validity), chat info text, canFill/canDrain (IFluidHandler plumbing), BlockAltar#dropItems, CreativeDagger, ApprenticeBloodOrb and other orb orbLevel values.
- Item names for vanilla recipe inputs (field_ references).

### Kept quirks of the altar

- Kept quirk: efficiency runes (effect 2) are counted and never used; the efficiency multiplier is 0.85^(speed runes) (`TEAltar.java:684`), so speed runes also give the efficiency.
- No block implements a faded rune (`IFadedRune` is an API interface for add-ons): nothing to port.
