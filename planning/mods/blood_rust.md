# Blood Magic: overview and design

Port of Blood Magic 1.3.3-17 (Minecraft 1.7.10, Agrarian Skies 2; `assets/agrarian/mods/BloodMagic-1.7.10-1.3.3-17.jar`, decompiled in `assets/decompiled/BloodMagic-1.7.10-1.3.3-17`, root package `WayofTime.alchemicalWizardry`, author WayofTime). One version in our packs. New name and id: `planning/mod-names.json`. Original namespaces in the textures: `alchemicalwizardry`.

## Design: crates

- `mods/blood_rust/src/` holds the rules with no engine type: `network` (LP per owner, orbs), `altar` (tiers, runes, crafting), `ritual` (layouts, costs, one module per ritual family), `spell` (chain, costs, effects), `alchemy` (recipes, reagents, potions), `demon` (summons, meteors, village), `omega`, `sigil`.
- `mods/blood_rust/hooks/src/glue/` wires them through `mod_api::Hooks`, one file per block or item family; the shapes of `mods/icbm/hooks` are the model (block parts, movers for projectiles, level attachments for saved state).
- LP is Blood Magic's own unit. It is not EU, RF or MJ and never converts to them. The life essence fluid (1 mB = 1 LP) goes through the engine's fluid storage and `rekkit_core::fluid` tanks, so other mods' pipes move it.
- The soul network is one saved table per world, keyed by the owner's UUID, not the name the original uses (a rename must not lose the LP). Orbs and tools save the UUID and the name for the tooltip.
- Effects return a list of acts (as the rustbm blasts do), so that every ritual and spell is tested without an engine.

## Design: rules that hold everywhere

- Fix crashes, item or LP duplication and desyncs; keep the other quirks of the original and name them in the block's contract (`planning/classic-bug-policy.md`).
- Every scan of an area (rituals, sigils, meteors, demon village) has a cap per tick, and the rest goes on in the next tick.
- A ritual, meteor or teleposer that changes blocks asks for the owner's permission at each block where the engine can answer.
- Textures are the original's until step 6 replaces them.

## Uses from rekkit_core

`materials` (wrench, ores and ingots by `c:` tag for the meteors), `inventory`, `fluid`, `side`, `multiblock` (altar tiers, ritual layouts), `util`. Nothing is missing from the core as far as the outline shows; a reagent tank is `fluid`'s tank with a reagent id.

<!-- parts:begin (make spec-merge writes this; edit the part files) -->
## Part details

### alchemy

# Blood Magic alchemy part (spec-writer pass, partial)

Source: BloodMagic-1.7.10-1.3.3-17, root WayofTime.alchemicalWizardry. Read: TEWritingTable (update, helpers), AlchemyRecipe, AlchemyRecipeRegistry, AlchemicalWizardry registrations (recipes lines 1150-1978, potions 2571-2675, reagent registries 3051-3103), ReagentRegistry (initReagents), TEAlchemicCalcinator (tickProgress), TEReagentConduit (class header), AlchemyFlask (tooltip only), AlchemyPotionHelper (getPotionEffect), CombinedPotionRegistry (getResultantPotion), PotionSoulFray, AlchemicalPotionCreationHandler (outline).

## Alchemic chemistry set (TEWritingTable, block writing table)
- Slots (sizeInv 7): 0 = blood orb, 1-5 = recipe inputs, 6 = output. Side DOWN exposes only slot 6 for extraction; other sides expose 0-5.
- Crafting: progress needed 100 ticks. Each tick LP is syphoned from the orb network (amountUsed x speed), progress += speed. Speed is 1, or 5 while accelerationTime > 0.
- Recipe match: AlchemyRecipe.doesRecipeMatch. Orb level must be >= recipe tier. Inputs are unordered; each recipe slot needs a distinct input with the same item and meta (meta 32767 = any). A block input never matches a non-block recipe item. Recipes shorter than 5 pad with null.
- Output: if slot 6 is empty, it gets the result. If slot 6 holds the same item and has room, the count adds up. Inputs are consumed one each (container items return their container).
- Potion branches (checked before the recipe branch): flask + registered ingredient + catalyst (power/lengthening, 100 ticks, consumes flask, ingredient, catalyst, sets concentration or duration factor by catalyst level); flask + ingredient + binding agent (success roll with the agent's rate, failure explodes at flask position with power 2.0, no block damage); blank slate + flask (sets throwable); filling agent + flask (reduces flask damage by the agent's fill amount); flask + combination catalyst (CombinedPotionRegistry).
- Recipes: see alchemy.json "alchemy_recipes" (all 59). The first registered recipe whose inputs are present wins, extra inputs are allowed: soul sand (3 sand, water bucket, weak blood shard) is registered before clay balls (sand, water bucket).

## Alchemy potions (flask, agents, catalysts)
- Flask: AlchemyFlask item; NBT holds a list of AlchemyPotionHelper (potionID, tickDuration, concentration, durationFactor).
- Effect duration = tickDuration x 0.5^concentration x 2.6666667^durationFactor; amplifier = concentration. Instant health/harm (vanilla 6 and 7) use duration 1.
- Combined flask effect: duration = average of both scaled durations, amplifier = average concentration.
- Ingredient -> effect (AlchemicalPotionCreationHandler.addPotion, initAlchemyPotionRecipes): see "features" entry alchemy_potion_ingredients.
- Catalysts: isConcentration picks power (concentration) or lengthening (duration factor); catalyst level value not read.
- Binding agent success rate, filling agent fill amounts, combination catalyst: the agent classes were not read (not read).

## Custom potion effects (common/potion)
- 17 Potion subclasses, constructor (id, isBadEffect, iconIndex). Registration in AlchemicalWizardry preInit (lines ~1106-1117). Ids come from BloodMagicConfiguration "Potion ID" defaults: Drowning 100, Flight 104, SoulFray 111. Other defaults not read.
- SoulFray: each tick clears curative items. Its effect on the player (AlchemicalWizardryEventHooks line 156) subtracts 0.25 x (1 + level) from a value not read further.
- Flight: AlchemicalWizardryEventHooks line 497 checks it; RitualEffectFlight applies it for 600 ticks (with aether) or 20 ticks.
- The other 14 potions: ids, names and event logic not read.

## Reagents (api/alchemy/energy)
- 15 reagents, each created with a colour (ReagentRegistry.initReagents): sanctus 255,255,0; incendium 255,0,0; aquasalus 0,0,255; magicales 150,0,146; aether 105,223,86; crepitous 145,145,145; crystallos 135,255,231; terrae 147,48,13; tenebrae 86,86,86; offensa 126,0,0; praesidium 135,135,135; orbisTerrae 32,94,14; virtus 180,0,0; reductus 20,93,2; potentia 64,81,208.
- Item -> reagent (initReagentRegistries): each listed item gives 1000 units. Items: see alchemy.json "reagent_sources".
- Alchemic calcinator (TEAlchemicCalcinator): LP per tick 10 from the orb in slot 0; 200 ticks per reagent unit; input slot 1; fills a 2000-unit buffer tank; buffer transfer rate 20 (not checked further). Reagent conduit base class: 2 tanks x 2000, tick rate 20, max 5 connections, colour is averaged over tanks.
- Crystal belljar (TEBellJar), alchemy relay, reagent conduit link rules: not read beyond the class header.

## Hazards and hooks
- Writing table syphons LP every tick while crafting: if the orb network is empty the craft stalls (no error).
- Potion failure explodes the flask position (power 2.0).
- No hooks outside Horizon defaults identified.

## Gap fills (spec-writer, alchemy-gaps pass)
- Custom potions: all 17 read from AlchemicalWizardryEventHooks and the potion classes (all 17 classes are empty: ctor and func_76399_b only). Per-level numbers are in alchemy.json "effects". Inhibit, Demon Cloak and the client-side Deaf action are not read further.
- Agents: binding success 0.4^n (weak) and 0.65^n (standard), n = potion effects in the flask. Failure chance = 1 - rate; failure consumes flask, ingredient and agent and explodes power 2.0 at (x, y+1, z), entity null. Filling amounts by n: see alchemy.json "filling_agents".
- Crystal belljar: BlockBelljar -> TEBellJar, 1 tank 16000, 1 connection, redstone output 15 x amount / capacity.
- Alchemy relay: BlockReagentConduit -> TEReagentConduit, 2 x 2000, 20 units per tick, stops when redstone-powered. Tank segmenter and destination clearer read; the item that creates links (alchemic router) not read.
- Recipe counts read: cracked_runic_plate 2, imbued_runic_plate 1, soul_runic_plate 1, complex_spell_crystal 1. runic_plate still "not read".

### altar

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

### blocks

# blood_rust: block registry (blocks part)

Source: `ModBlocks` (init, registerBlocksInPre: 39 `GameRegistry.registerBlock` calls), the `common/block` classes, `BlockDemonChest` (demonVillage), `LifeEssence` and `AlchemicalWizardry#preInit` (fluid), `GuiHandler` (GUI ids), `CommonProxy#registerTileEntities`. Names from `assets/decompiled/BloodMagic-1.7.10-1.3.3-17/assets/alchemicalwizardry/lang/en_US.lang` (`tile.*.name`). Textures are the icon names the Java registers (`AlchemicalWizardry:<name>`); the png paths are not read. Material names are the vanilla 1.7.10 Material for the field id shown, not read in the Java.

Most blocks are hardness 2.0, resistance 5.0 and creative tab `tabBloodMagic`; light is 0 and no harvest tool is set, unless the row says otherwise. Energy is none in every row (see Not read). Facing is `none` everywhere: no class stores a placement direction. Orientable blocks (conduit, spell blocks) turn their input and output sides by right-click (`BlockOrientable`).

Registered: 39 blocks, 75 metas (blood rune 6, ritual stone 7, spell enhancement 15, paradigm 4, modifier 4, effect 4, crystal 2, enchantment glyph 2, and 31 blocks with one meta each).

| # | id | Name (lang) | Java class | Meta | Hardness / resistance | Material | Drops | Shape | Faces (icons) | GUI | Tile entity | What a player finds |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | blood_altar | Blood Altar | BlockAltar (registry "Altar") | 0 | 2 / 5 | rock | slot item, block | TESR, no bounds | top BloodAltar_Top, side BloodAltar_SideType2, bottom BloodAltar_Bottom | no | TEAltar | Holds one blood orb or item; comparator 0-15 from the orb's charge; sigil right-clicks print info |
| 2 | blood_rune | Blood Rune | BloodRune (ItemBloodRuneBlock) | 0-5 | 2 / 5 | iron | block | full | per meta: BlankRune, AltarCapacityRune, DislocationRune, OrbCapacityRune, BetterCapacityRune, AccelerationRune | no | none | Six altar runes; effects 0,5,6,7,8,9 |
| 3 | life_essence | Life Essence | LifeEssenceBlock (BlockFluidClassic), fluid LifeEssence | 0 | not set / not set | water | none | fluid, density 2000, viscosity 2000, colour 15658734 | lifeEssenceStill | no | none | Flowing fluid; canDisplace refuses solid materials |
| 4 | speed_rune | Speed Rune | SpeedRune (extends BloodRune) | 0 | 2 / 5 | iron | block | full | SpeedRune | no | none | Altar rune, effect 1 |
| 5 | efficiency_rune | Efficiency Rune | EfficiencyRune | 0 | 2 / 5 | iron | block | full | EfficiencyRune | no | none | Altar rune, effect 2 |
| 6 | rune_of_sacrifice | Rune of Sacrifice | RuneOfSacrifice | 0 | 2 / 5 | iron | block | full | RuneOfSacrifice | no | none | Altar rune, effect 3 |
| 7 | rune_of_self_sacrifice | Rune of Self-Sacrifice | RuneOfSelfSacrifice | 0 | 2 / 5 | iron | block | full | RuneOfSelfSacrifice | no | none | Altar rune, effect 4 |
| 8 | ritual_stone | Ritual Stone | RitualStone | 0-6 | 2 / 5 | iron | block | full | per meta: RitualStone, WaterRitualStone, FireRitualStone, EarthRitualStone, AirRitualStone, DuskRitualStone, LightRitualStone | no | none | A Scribe Tool right-click sets its rune type (costs one tool use) |
| 9 | master_ritual_stone | Master Ritual Stone | BlockMasterStone (registry "masterStone") | 0 | 2 / 5 | iron | block | full | MasterStone | no | TEMasterStone | Activation crystal right-click starts the ritual; breaking or exploding it calls the TE |
| 10 | filled_socket | Filled Socket | BlockSocket (registry "bloodSocket") | 0 | 2 / 5 | rock | slot item, block | full | BloodSocket | no | TESocket | Takes an ArmourUpgrade; empty hand takes it back |
| 11 | imperfect_ritual_stone | Imperfect Ritual Stone | ImperfectRitualStone | 0 | 2 / 5 | iron | block | full | ImperfectRitualStone | no | none | Right-click reads the block on top: storm, zombie, night, or potion; costs network LP |
| 12 | soul_armour_forge | Soul Armour Forge | ArmourForge (registry "armourForge") | 0 | 2 / 5 | iron | block | full | SoulForge | no | none | Sockets laid out as a paradigm forge a bound armour piece (lightning) |
| 13 | empty_socket | Empty Socket | EmptySocket | 0 | 2 / 5 | iron | block | full, not opaque | EmptySocket | no | none | Socket slot for the armour forge |
| 14 | bloodstone_brick | Bloodstone Brick | BloodStoneBrick | 0 | 2 / 5 | iron | block | full | BloodStoneBrick | no | none | Plain brick |
| 15 | large_bloodstone_brick | Large Bloodstone Brick | LargeBloodStoneBrick | 0 | 2 / 5 | iron | block | full | LargeBloodStoneBrick | no | none | Plain brick; schematic saver target |
| 16 | alchemic_chemistry_set | Alchemic Chemistry Set | BlockWritingTable (registry "blockWritingTable") | 0 | 2 / 5 | wood | contents, block | collision [7,0,7,9,15,9] + [0,0,0,16,2,16]; TESR | top AlchemicChemistrySet, side BloodAltar_SideType2, bottom BloodAltar_Bottom | yes: GuiWritingTable / ContainerWritingTable (GUI id 0) | TEWritingTable | Right-click opens its container |
| 17 | spell_table | Spell Table | BlockHomHeart (registry "blockHomHeart") | 0 | 2 / 5 | rock | block | full | top HomHeart_top, side HomHeart_side, bottom HomHeart_bottom | no | TEHomHeart | Blank Spell right-click stores its position on the spell |
| 18 | arcane_pedestal | Arcane Pedestal | BlockPedestal (registry "blockPedestal") | 0 | 2 / 5 | rock | slot item, block | [3,0,3,13,9.6,13]; TESR | top ArcanePedestal, side and bottom BloodSocket | no | TEPedestal | Holds one item (place or take) |
| 19 | arcane_plinth | Arcane Plinth | BlockPlinth (registry "blockPlinth") | 0 | 2 / 5 | rock | slot item, block | [1,0,1,15,14,15]; TESR | top ArcanePlinth, side and bottom BloodSocket | no | TEPlinth | Holds one item (place or take) |
| 20 | teleposer | Teleposer | BlockTeleposer (registry "blockTeleposer") | 0 | 2 / 5 | rock | contents, block | full | top Teleposer_Top, sides and bottom Teleposer_Side | yes: GuiTeleposer / ContainerTeleposer (GUI id 1, when not holding a TelepositionFocus) | TETeleposer | Focus right-click stores a target; otherwise the GUI opens |
| 21 | spectral_block | Spectral Block | SpectralBlock (registry "spectralBlock") | 0 | not set / not set | rock | none | full, not opaque | SpectralBlock | no | TESpectralBlock | Temporary block that vanishes after its duration |
| 22 | blood_light | Blood Light | BlockBloodLightSource (registry "bloodLight") | 0 | not set / not set | cloth | none | collision [6.4,6.4,6.4,9.6,9.6,9.6] | BlockBloodLight | no | none | Light 15; red dust particles |
| 23 | spell_conduit | Spell Conduit | BlockConduit (extends BlockOrientable) | 0 | 2 / 5 | rock | block | TESR | top BloodAltar_Top, side BloodAltar_SideType2, bottom BloodAltar_Bottom | no | TEConduit | Right-click cycles output side, sneak cycles input |
| 24 | spell_paradigm | Particle Generator, Self Augmentator, Melee Aggregator, Tool Forger | BlockSpellParadigm (ItemSpellParadigmBlock) | 0-3 | 2 / 5 | rock | block | TESR | not read | no | TESpellParadigmBlock | Complex Spell Crystal right-click stores a position; otherwise orientable |
| 25 | spell_enhancement | Spell Empowerer, Dampener, Augmentor | BlockSpellEnhancement (ItemSpellEnhancementBlock) | 0-14 | 2 / 5 | rock | block | TESR | not read | no | TESpellEnhancementBlock | Five tiers each of empowerer, dampener and augmentor |
| 26 | spell_modifier | Spell Modifier | BlockSpellModifier (ItemSpellModifierBlock) | 0-3 | 2 / 5 | rock | block | TESR | not read | no | TESpellModifierBlock | Default, offensive, defensive, environmental |
| 27 | spell_effect | Spell Effect Block | BlockSpellEffect (ItemSpellEffectBlock) | 0-3 | 2 / 5 | rock | block | TESR | not read | no | TESpellEffectBlock | Crucible of Fire, Ice Maker, Wind Generator, Earth Former |
| 28 | spectral_container | Spectral Container | BlockSpectralContainer (registry "spectralContainer") | 0 | not set / not set | cloth | none | none (no collision, isAir) | BlockBloodLight | no | TESpectralContainer | Invisible holder of one item, times out |
| 29 | demon_portal | Demon Portal | BlockDemonPortal (registry "demonPortalMain") | 0 | 1000 / 10000 | rock | block | full | DemonPortal | no | TEDemonPortal | Hard to break; right-click goes to the TE and returns false |
| 30 | schematic_saver | Schematic Saver | BlockSchematicSaver (registry "blockSchemSaver") | 0 | 2 / 5 | rock | block | not read | not read (no icons in class) | no | TESchematicSaver | Right-click on a side sets the save area |
| 31 | alchemy_relay | Alchemy Relay | BlockReagentConduit (registry "blockReagentConduit") | 0 | 2 / 5 | cloth | block | TESR | SimpleTransCircle | no | TEReagentConduit | Moves reagents |
| 32 | alchemic_calcinator | Alchemic Calcinator | BlockAlchemicCalcinator (registry "blockAlchemicCalcinator") | 0 | 2 / 5 | rock | contents, block | TESR | not read (no icons in class) | no | TEAlchemicCalcinator | Slot 0 takes a blood orb, slot 1 any other item |
| 33 | crystal_belljar | Crystal Belljar | BlockBelljar (registry "blockCrystalBelljar") | 0 | 2 / 5 | glass | block with tank NBT | TESR | not read (no icons in class) | no | TEBellJar | Keeps reagent tanks on place and on drop; redstone output from TE |
| 34 | demon_chest | Demon's Chest | BlockDemonChest (extends BlockChest) | 0 | 2.5 / BlockChest default | wood | chest contents (not read) | chest (not read) | BlockChest default | inherited chest GUI (not read) | TEDemonChest | Chest that notifies its portal |
| 35 | crystal_cluster | Crystal Cluster, Crystal Cluster Brick | BlockCrystal (registry "blockCrystal", ItemCrystalBlock) | 0-1 | 2 / 5 | iron | block | full | meta 0 ShardCluster, meta 1 ShardClusterBrick | no | none | Two decorative variants |
| 36 | mimic_block | Mimic Block | MimicBlock (registry "blockMimic") | 0 | 2 / 5 | water | none | copies the stored block | copies the stored block | no | TEMimicBlock | Looks and hits like the block it stores; drops nothing |
| 37 | enchantment_glyph | Glyph of the Adept Enchanter, Glyph of Arcane Potential | BlockEnchantmentGlyph (registry "blockEnchantmentGlyph", ItemEnchantmentGlyphBlock) | 0-1 | 2 / 5 | iron | block | full | LargeBloodStoneBrick base; meta 0 GlyphEnchantability, meta 1 GlyphEnchantmentLevel | no | none | Enchantability 1 or level 1; stability -10 or -20 per face |
| 38 | stability_glyph | Glyph of Rigid Stability | BlockStabilityGlyph (registry "blockStabilityGlyph", ItemStabilityGlyphBlock) | 0 | 2 / 5 | iron | block | full | LargeBloodStoneBrick base; GlyphStability1 | no | none | Adds 2 stability per touching face |
| 39 | incense_crucible | Incense Crucible | BlockCrucible (registry "blockCrucible") | 0 | 2 / 1.5 | anvil | slot item, block | [5,0,5,11,10,11]; not opaque | top Crucible_Top, side Crucible_Side, bottom Crucible_Bottom | no | TECrucible | Holds one incense; redstone output; particles |

## Shapes and renderers

- Rows marked TESR (getRenderType -1) draw their model in a TileEntitySpecialRenderer, not read.
- Rows marked "full" set no bounds and do not override the render type: a cube with the sprites above.
- Rows with "not read" are the spell blocks' sprites and the blocks with no icons in their class; their model is not read.

## Not read, and open

- Tile entity registration: `CommonProxy#registerTileEntities` registers only `TEAltar` ("containerAltar") and `TEMasterStone` ("containerMasterStone"). The other block tile entities are not registered there; the place is not read (probably `AlchemicalWizardry#load`, lines 601-2354). Their registration ids are not read.
- `BlockDemonChest` inherits `BlockChest`: the chest's model, size and slots are not read.
- Spell blocks' textures and TESR models (four classes, `BlockOrientable` subclasses): not read.
- The GUI size, slots and gauges for `GuiWritingTable`, `GuiTeleposer` and the container classes: not read (this slice gives only the container class).
- Energy: no class in this slice implements an energy interface; the TE classes (where energy would live) are not read, so `energy` is null by reading the blocks only.
- Harvest tool and level: no class calls setHarvestLevel; the tool column is "not set in class".
- The lang file keys for the blood rune and spell metas are paired with metas by order, not by a read map.

## Tile entities, renderers and GUIs (gap pass)

Tile entity ids: AlchemicalWizardry.load() (AlchemicalWizardry.java:1128-1151, inside load 601-2354); CommonProxy.java:52-53 registers containerAltar and containerMasterStone again. Renderers: ClientProxy.java:155-170 (bindTileEntitySpecialRenderer; lines 165, 167, 168 not read).

| block | tile_entity_id | renderer / model / texture |
|---|---|---|
| blood_altar | containerAltar | TEAltarRenderer (ClientProxy); model models/bloodaltar-fixeUV.obj via ModelBloodAltar (IModelCustom); item renderer texture altar.png |
| master_ritual_stone | containerMasterStone | RenderMasterStone (ClientProxy); texture not read |
| filled_socket | containerSocket | no renderer bound for TESocket in ClientProxy |
| alchemic_chemistry_set | containerWritingTable | RenderWritingTable (ClientProxy); texture models/WritingTable.png |
| spell_table | containerHomHeart | no renderer bound for TEHomHeart in ClientProxy |
| arcane_pedestal | containerPedestal | RenderPedestal (ClientProxy); texture models/Pedestal.png |
| arcane_plinth | containerPlinth | RenderPlinth (ClientProxy); texture models/Plinth.png |
| teleposer | containerTeleposer | no renderer bound for TETeleposer in ClientProxy |
| spectral_block | containerSpectralBlock | none |
| spell_conduit | containerConduit | RenderConduit (ClientProxy); texture models/Conduit.png; model not read |
| spell_paradigm | containerSpellParadigmBlock | RenderSpellParadigmBlock (ClientProxy); model ModelSpellParadigmBlock (ModelBase class, file not read); texture per meta from TE.getResourceLocationForMeta (not read); item renderer names models/SpellParadigmProjectile, SpellParadigmSelf, SpellParadigmMelee, SpellParadigmTool .png |
| spell_enhancement | containerSpellEnhancementBlock | RenderSpellEnhancementBlock (ClientProxy); class and model not read; item renderer names models/SpellEnhancementPower1-4, Cost1-4, Potency1-4 .png |
| spell_modifier | containerSpellModifierBlock | RenderSpellModifierBlock (ClientProxy); model ModelSpellModifierBlock (ModelBase, file not read); texture per meta from TE (not read); item renderer names models/SpellModifierDefault, SpellModifierOffensive, SpellModifierDefensive, SpellModifierEnvironmental .png |
| spell_effect | containerSpellEffectBlock | RenderSpellEffectBlock (ClientProxy); class and model not read; item renderer names models/SpellEffectFire, SpellEffectIce, SpellEffectWind, SpellEffectEarth .png |
| spectral_container | spectralContainerTileEntity | none |
| demon_portal | containerDemonPortal | none |
| schematic_saver | containerSchematicSaver | no renderer bound for TESchematicSaver in ClientProxy |
| alchemy_relay | containerReagentConduit | RenderReagentConduit (ClientProxy); texture models/SimpleTransCircle.png; model not read |
| alchemic_calcinator | containerAlchemicCalcinator | RenderAlchemicCalcinator (ClientProxy); textures models/AlchemicalCalcinator.png and models/Reagent.png; model not read |
| crystal_belljar | containerBellJar | RenderCrystalBelljar (ClientProxy); textures models/CrystalBelljar.png and models/Reagent.png; model not read |
| demon_chest | containerDemonChest | no renderer bound for TEDemonChest in ClientProxy; BlockChest renderer inherited (not read) |
| mimic_block | containerMimic | none |
| incense_crucible | containerCrucible | none |

GUI layouts: alchemic_chemistry_set (ContainerWritingTable, GuiWritingTable 176x222, gui/WritingTable.png) and teleposer (ContainerTeleposer, GuiTeleposer 176x121, gui/Teleposer.png) are in blocks.json "gui". Demon chest: no container class; vanilla chest inherited.

### demons

# Blood Magic: demons, summons, meteors, demon village (outline)

Source: BloodMagic-1.7.10-1.3.3-17, root WayofTime.alchemicalWizardry. Numbers marked "not read" were not opened.

### Demon base (EntityDemon)
EntityDemon extends EntityTameable implements IDemon (common/entity/mob/EntityDemon.java). Ownership is vanilla tameable; ctors call setTamed(false). Drops a demon crystal when dropCrystal is set (func_70628_a, not read in full). Owner set in the summon path: not read.

### Summoned demons (common/entity/mob)
- Fallen Angel (FallenAngel, id 20): 0.3 speed, arrow attack 1.0 every 40 ticks, range 15.
- Lower Guardian (id 21): 0.3 speed, melee only (7-21 damage, throws the target up 0.4).
- Bile Demon (id 22): 0.2 speed, 1.3x2.0 size, melee and follow.
- Winged Fire Demon (id 23): speed 0.3, health 200 untamed, 100 tamed; ranged only (fire projectile, damage 20). It walks: field_70178_ae is the fire immunity flag, not flight.
- Small Earth Golem (id 24): speed 0.4, ranged, health 10 untamed, damage 2; 0.2x1.0 size not verified here.
- Ice Demon (id 25): 0.4 speed, arrow attack 30/50 ticks.
- Boulder Fist (id 26): 0.3 speed, melee 1.2 plus ranged boulder.
- Shade (id 27): 0.3 speed, melee, aggro on players.
- Elementals (ids 28-33, Air, Water, Earth, Fire, Shade, Holy): EntityElemental base, 100 max health, 0.3 speed, flying AI (func_70626_be not read), inflictEffectOnEntity per element.
- Demon grunts (ids 34-43): EntityMinorDemonGrunt in demonHoard/demon (0.3 speed, arrow attack 1.0 per 40 ticks, collide 1.2, portal Int3). Fire, Wind, Ice, Earth and Guardian variants are registered; their classes not read.

### Projectiles (common/entity/projectile, ids 0-13)
Tracking range 128 (meteor 120), update rate 5 or 3. Fire, Ice, Explosion, Holy, WindGust, LightningBolt, Water, Mud, Teleport, EnergyBlast (base), BazookaMain and Secondary, BloodLight: one class each, hit effects not read. EntityMeteor extends EnergyBlastProjectile; onImpact runs the meteor paradigm.

### Demon summons (SummoningRegistry, AlchemicalWizardry init lines 1443-1577)
Each summon is registerSummon(helper, ring1, ring2, ring3, amountUsed=0, orbLevel). Level 4 for most, level 5 for Bile Demon and Winged Fire Demon. Ingredients use the essence variables (sanctus, aether, tenebrae, terrae, crepitous, crystallos, aquasalus, incendium, magicales). Full list in demons.json. LP cost is 0 in every registration. Orb level-to-name mapping (4 master, 5 archmage) is by item order, not read.
Lookup: SummoningHelperAW#getEntity maps the id to a class; unknown id gives EntityPig.

### Meteors (common/summoning/meteor)
MeteorRegistry.registerMeteorParadigm(stack, oreArray, radius) for diamond (default radius 5), stone (16), iron block (7), nether star (3). Radii come from BloodMagicConfiguration (meteor category). Ore arrays are config defaults in BloodMagicConfiguration.syncConfig (demons.json meteors; weight out of maxChance 1000). MeteorParadigm.createMeteorImpact (not read) uses MeteorParadigmComponent chances out of 1000.

### Demon village and portal (common/demonVillage)
- Start: TEDemonPortal#start and createParty. Party for a delay, 1 in 20 chance per tick, then an explosion of power 15 and initialize (TEDemonPortal#initialize, line 213).
- initialize: random DemonType, a 3x3 grid (border type 3, centre type 1), roadCooldown 10, houseCooldown 25, hoardCooldown 40, one road, then one tier-1 portal building (buildingStage 0).
- Tick (func_145845_h, line 259): lockdown timer down, incrementPoints/assignPoints, then either build stages 0-2 (createPortalBuilding) or, on cooldown: road (createRandomRoad), house (createRandomBuilding 0, tier), demon hoard (createRandomDemonHoard, while hoardList size is at most 100). When demonHouseCooldown exceeds tierCostList (1500) the tier rises.
- Chances: road 0.3, house 0.6, portal 0.5, hoard 0.8. Portal tick rate 1.0. Limits: limit 100, demonLimit 100.
- Roads: DemonVillagePath, constructFullPath(clearance); canGoDown true, tunnelling and bridges off. Road radius and block rules not read.
- Buildings: BuildingSchematic (name, door, tier, type, blockList of BlockSet, buildAll); DemonBuilding BUILDING_HOUSE 0 and BUILDING_PORTAL 1. Schematic contents not read.
- Hoards: DemonPacketRegistry.spawnDemons by name and DemonType, tier and guardian flag; packets (DemonHoardPacket, DemonPacketMinorGrunt) not read beyond their abstract methods.
- Demon chest: TEDemonChest extends TileEntityChest; on open it notifies its portal. DemonVillageLootRegistry.init: vanilla dungeonChest and pyramidDesertyChest contents plus base items 28 and 29 (1-2 each, weight 5). populateChest(tier) uses the one pool.

### Not read
Projectile hit effects, Winged Fire Demon and Small Earth Golem ranged attacks (func_82196_d), Lower Guardian AI, schematic contents, hoard packets, DemonType values beyond WIND and FIRE, grunt Guardian variant constructors.

### devices

# blood_rust devices part (spec-writer, devices pass)

Read in this pass: TETeleposer (update), BlockTeleposer#swapBlocks, TelepositionFocus, TECrucible (update), PlayerSacrificeHandler, OmegaArmour (tick, enchant substitute, key), OmegaParadigm (convert, drain, regen gate), OmegaStructureHandler (isStructureIntact), ArmourForge (activation, paradigm validity), AlchemicalWizardryEventHooks (most handlers), rune getRuneEffect, SoulNetworkHandler#setMaxOrbToMax, orbLevel of the six orb classes, ImperfectRitualStone#func_149727_a.
Not read (after the gap-fill pass): getRSPowerOutput, incense decay (where APISpellHelper incense drops), OmegaParadigm#getMaxAdditionalHealth, onEntityUpdate (custom potions, other agent), RitualEffectLeap and RitualEffectBiomeChanger bodies, routing focus logic bodies (filter match), commands bodies, incense decay body, mimic rendering and drops, spectral container return.

## Teleposer (TETeleposer, BlockTeleposer)
- Trigger: a rising redstone edge (power goes from 0 to nonzero). No period; one swap per edge. Server side only.
- Needs a TelepositionFocus in slot 0 whose stored target is another TETeleposer in its world (or another dimension). Same teleposer as target: nothing.
- Focus level L (telepositionFocus = level 1). Swap area: (2L-1) wide, (2L-1) wide, 2L-1 layers, starting one above the teleposer and one above the target.
- Cost: damage = floor(0.5 * sqrt(dx^2 + (dy+1)^2 + dz^2)) to the target. Check: damage*(2L-1)^3 + damage*entities against the focus's soul network. Then syphon damage*(blocks swapped) + damage*entities (entities counted only within the same world).
- Swap per block pair (BlockTeleposer#swapBlocks): both air = no-op. Fires a cancellable TeleposeEvent. Portal blocks are not swapped unless the caller is a demon portal. Mob spawners may swap. Tile entities are recreated at the other side. Sounds at both ends.
- Entities in the box above the teleposer (radius L-1) and above the target move to the other side (SpellHelper.teleportEntityToDim across dimensions).
- Blacklist (onTelepose): swap cancelled if either block (id+meta) is on the teleposer blacklist.

## Soul armour forge (ArmourForge)
- Right-click on the server with the forge's layout (getArmourType, getDirectionForArmourType not read). isParadigmValid: every component offset must hold a TESocket, else nothing.
- Each component socket is emptied and set to air. An ArmourUpgrade item in a socket is added to the armour piece (hasAddedToInventory). Other items are lost.
- A lightning bolt strikes 5 above the forge at a random offset within radius 5. The bound armour piece (plate, leggings, helmet or boots by type) drops 1 above the forge.

## Omega armour (OmegaArmour, OmegaParadigm, OmegaRegistry, OmegaStructureHandler)
- Activation (OmegaParadigm#convertPlayerArmour): the player must wear bound helmet, plate, leggings and boots. Each is replaced by the paradigm's omega piece via getSubstituteStack. The caller of convertPlayerArmour is not read.
- Substitute stack: copies NBT; enchantability capped at 70; enchantment level passes capped at 30 (extra passes beyond 30 add more rolls); enchants in illegalEnchantmentList removed; for each enchant, two or more at the highest rolled level add half their count to a new next level; a lower level never carries up while a higher one is present, and the highest level is applied. Stability and affinity parameters only seed the random.
- Reagent drain: OmegaParadigm#getCostPerTickOfUse = 1.0 per tick from the player's reagent; no drain when the chest piece has omega stalling active.
- Regen (omegaUpdateReagentAndHpEvent): needs the full set worn and reagent > 0. Every tickRate ticks (Regeneration divides it by 1.5^(amp+1), min 1) heal min(reagent/costPerPoint, healPerTick, missing) additional HP, costing that much reagent times costPerPoint. A hit sets the regen cooldown to 400 ticks; cooldown drops by 1 each tick (Soul Harden and Soul Fray change it randomly).
- Missing the full set: reagent set to 0, max reagent 0, additional HP 0. Reagent at 0: every omega piece reverts (revertArmour).
- Damage (onLivingHurtEvent): additional HP absorbs damage first. Overflow is applied to the player. The paradigm's onHPBarDepleted runs when the bar breaks while its chest piece is worn.
- Structure check: OmegaStructureHandler.isStructureIntact always returns true (stub). Stability factor not read.
- Anvil: bound armour cannot be combined on an anvil (onAnvilUpdateEvent cancels when either input is BoundArmour).

## Routing (common/routing)
- RoutingFocusLogicLimitDefault: limit 0 by default, implements ILimitingLogic (getRoutingLimit). Other limit variants: global, ignore-meta, match-NBT, mod-items. Filter variants: ignore-meta, match-NBT, mod-items. Item ids in items.json (input_routing_focus, output_routing_focus_*, default_output_routing_focus). Logic bodies not read. No routing tile entity checked.

## Incense crucible (TECrucible, PlayerSacrificeHandler)
- Slot 0 takes an IIncense item. When the timer is empty it takes one item and copies colour, duration (ticksRemaining), min, max and tick rate from it. Radius 5 (horizontal and vertical).
- Each tick each player in range: if incense is at least min and below max, add min(tickRate, max - incense), and ticksRemaining drops by 1 per player incremented.
- State: 2 when at least one player was incremented; 1 when all players are at max; 0 when none in range or the timer ends. Redstone output (getRSPowerOutput) not read.
- Sacrifice modifier: 1 + incense * 0.001 (PlayerSacrificeHandler.getModifier). Soul Fray duration 400 ticks (constant only).

## Event hooks (AlchemicalWizardryEventHooks, custom-potion logic left out)
- onEntityInteractEvent: Omega wearer with empty hand -> paradigm empty-hand interact; holding an EnergySword -> bound-sword interact.
- onAnvilUpdateEvent: cancels when either input is BoundArmour.
- onLivingHurtEvent (HIGHEST): see Omega damage above; regen cooldown 400 when additional max HP > 0.
- omegaUpdateReagentAndHpEvent (LivingUpdate): see Omega regen above.
- onPlayerDamageEvent (HIGHEST): projectile protection potion only (skip).
- onLivingSpawnEvent (CheckSpawn): denies mob spawns inside a running AW028SpawnWard master stone's box (horizRadius, vertRadius); allows forced spawns in AW029VeilOfEvil boxes (not creepers).
- onPlayerRespawnEvent: if respawnWithDebuff, Soul Fray for 6000 ticks at amplifier 0.
- onLivingJumpEvent, onEndermanTeleportEvent, onEntityDamaged: custom-potion only (skip).
- onEntityUpdate: 207 lines, mostly custom potions (not read here).
- onTelepose: cancels swap when a block matches the teleposer blacklist.
- onEntityDeath: killing an IDemon grants demonSpawn; killing an IHoardDemon grants demons.
- onConfigChanged and isManaBurst (Botania): not read.

## Runes (getRuneEffect)
- speed_rune 1, efficiency_rune 2, rune_of_sacrifice 3, rune_of_self_sacrifice 4. What the effect ids do in ritual logic not read.

## Orbs (orbLevel)
- weak 1 (EnergyBattery default), apprentice 2, magicians 3, master 4, archmages 5, transcendent 6.
- EnergyBattery calls SoulNetworkHandler.setMaxOrbToMax(owner, orbLevel): sets owner's LifeEssenceNetwork maxOrb to max(given, current) and saves. Call site context not read.

## Imperfect ritual stone (ImperfectRitualStone#func_149727_a)
- Right-click, not for fake players. Block above decides the effect; the costs are the ritualWeakCost* and ritualWeakDisabled* config values (read from the config class, not read here).
- Water above: thunderstorm, lightning 2 above, network drain (not in creative).
- Block field_150402_ci above: spawns a zombie with fire resistance (2000 ticks), strength amp 7 (20000 ticks), resistance amp 3 (20000 ticks), lightning. Potions by obfuscated field name; names not confirmed.
- Block field_150368_y above: lightning, time set to the next 13800 mark; network drain.
- Block field_150357_h above: resistance amp 1 for 1200 ticks on the clicker; lightning. The block's return value is false (no further use).

## Config (BloodMagicConfiguration)
- DEFAULT_COLOR_LIST "100,f; 80,7; 60,e; 40,6; 25,c; 10,4" (incense colour thresholds). Other options and their defaults: syncConfig not read.

## Commands (common/commands)
- /bloodmagic (CommandBloodMagic) holds a map of sub-commands: CommandBind, CommandUnbind, CommandSN. Bodies not read.

## Harvest (common/harvest)
- BloodMagicHarvestHandler implements IHarvestHandler: canHandleBlock, getHarvestMeta, harvestAndPlant, getSeedItem. Bodies not read.

## Gap fill: config defaults (BloodMagicConfiguration#syncConfig, lines 50-298)
Only the player-noticed options; ritual and potion blacklists are all false by default. Ritual costs are in rituals_a.md and left out here. Config file sections, default in brackets:
- Dungeon Loot Chances: standardBindingAgent [30], mundanePowerCatalyst [20], averagePowerCatalyst [10], greaterPowerCatalyst [5], mundaneLengtheningCatalyst [20], averageLengtheningCatalyst [10], greaterLengtheningCatalyst [5].
- Potion ID: Drowning 100 through Amphibian 116 (17 custom potion ids, Drowning 100, Boost 101, ProjProt 102, ... SoulFray 111, SoulHarden 112, Deaf 113, FeatherFall 114, DemonCloak 115, Amphibian 116).
- meteor: maxChance [1000]; doMeteorsDestroyBlocks [true]; diamondMeteorRadius [5]; stoneMeteorRadius [16]; ironBlockMeteorRadius [7]; netherStarMeteorRadius [3]; four ore-weight string arrays (diamond: oreDiamond 100, oreEmerald 75, oreCinnabar 200, oreAmber 200; stone: oreCoal 150, oreApatite 50, oreIron 50; iron: 8 ores; netherStar: 7 ores).
- oreCrushing allowedOres [iron, gold, copper, tin, lead, silver, osmium].
- WimpySettings: IDontLikeFun [false]; RespawnWithDebuff [true]; causeHungerWithRegen [true]; causeHungerChatMessage [true]; disableBoundToolsRightClick [false]; UseFancyBoundArmour [true] (client render). lockdownAltar is forced false in code.
- Ritual Blacklist (one boolean per ritual, all [false]) and Ritual Blacklist.Weak (Night, Resistance, Thunderstorm, Zombie, all [false]).
- Alchemy Potion Blacklist: 26 booleans, all [false].
- Teleposer Blacklist: Blacklist [empty]; entries are modid:blockname:meta on new lines.
- Demon Configs: Building Grid Delay [25]; Road Grid Delay [10]; Demon Hoard Delay [40]; Demon Road Chance [0.3]; Demon House Chance [0.6]; Demon Portal Chance [0.5]; Demon Hoard Chance [0.8]; Portal Tick Rate [0.1]; canRoadGoDown [true]; tunnelIfObstructed [false]; createBridgeInAirIfObstructed [false]; demonGridSpaceLimit [100]; demonHoardLimit [100]; IsDemonRitualCreativeOnly [false].
- Lp Costs (sigils, not rituals): Air Sigil [50]; Sigil of the Blood Lamp [10]; Harvest Goddess Sigil [500]; Lava Sigil [1000]; Sigil of Elemental Affinity [200]; Sigil of Ender Severance [200]; Sigil of the Green Grove [150]; Sigil of Haste [250]; Sigil of Magnetism [50]; Sigil of Suppression [400]; Sigil of the Phantom Bridge [100]; Sigil of the Fast Miner [100]; Sigil of the Whirlwind [250]; Sigil of Compression [200]; Void Sigil [50]; Water Sigil [100]. Weak rituals ([Weak Ritual] Night, Resistance, Thunderstorm, Zombie): [5000] each.
- ClientSettings (client only): AlchemyHUDxOffset [50]; AlchemyHUDyOffset [2]; LPHUDxOffset [12]; LPHUDyOffset [75]; Display Ritual Animation [true].
- Incense colour thresholds: DEFAULT_COLOR_LIST "100,f; 80,7; 60,e; 40,6; 25,c; 10,4".

## Gap fill: teleposition focus tiers
TelepositionFocus(level) stores the level; the item is unstackable (max stack 1). Levels from the constructors: base TelepositionFocus takes the level passed in by registration (1 per the earlier note; the registration call not read); EnhancedTelepositionFocus = level 2; ReinforcedTelepositionFocus = level 3; DemonicTelepositionFocus = level 4. Swap cube per teleposer is (2L-1) on each side: level 1 = 1 block, 2 = 3x3x3, 3 = 5x5x5, 4 = 7x7x7. Distance and LP cost per the Teleposer section above.

## Gap fill: incense
- APISpellHelper#getCurrentIncense / setCurrentIncense: the player's current incense is a float in the player's entity data under "BM:CurrentIncense" (0 when unset). Decay: not read.
- ItemIncense (IIncense) tiers, EnumIncense (min, max, tickRate per tick, duration in ticks, colour):
  - WOODASH: min 0, max 200, tickRate 1.0, duration 1000, colour (0.937, 0.898, 0.82). Also the default for an out-of-range meta.
  - RED: 200-600, tickRate 1.5, duration 1000, colour (1, 0, 0).
  - BLUE: 600-1200, tickRate 3.0, duration 1000, colour (0, 0, 1).
  - GREEN: 1200-2000, tickRate 4.0, duration 1000, colour (0, 1, 0).
  - PURPLE: 2000-3000, tickRate 5.0, duration 1000, colour (1, 0, 1).
- Crucible burns: per the Incense crucible section above; the timer is the item's duration (1000 ticks for every tier).
- Sacrifice modifier: 1 + incense * 0.001 (PlayerSacrificeHandler scalingOfSacrifice 0.001).

## Gap fill: mimic and spectral blocks
- MimicBlock (BlockContainer, TEMimicBlock): a disguised block. shouldSideBeRendered (func_149646_a) and canConnectRedstone (func_149747_d) defer to the contained block (true or default when no TE or no block). TEMimicBlock counts ticksRemaining down by 1 per tick; at 0 it returnContainedBlock() (puts the original block back). Created by createMimicBlockAtLocation(world, x, y, z, duration, block, meta[, reagent]). Rendering, hit effects, bounding box and drops not read.
- SpectralBlock (BlockContainer, TESpectralBlock): a temporary air-like block. Right-click (not sneaking): with an ItemBlock in hand, replaces itself with that block at the item's meta and uses one item (not in creative); with an empty hand, nothing and returns true; with any other item, returns false. TESpectralBlock counts ticksRemaining down by 1 per tick; at 0 it sets the block to air. createSpectralBlockAtLocation(world, x, y, z, duration) sets the duration; setDuration and resetDuration also change it (bodies beyond the signatures not read).
- BlockSpectralContainer (TESpectralContainer, holds one item): isReplaceable and isAir overrides (bodies not read). Its TE counts ticksRemaining the same way and returnContainedBlock() on expiry (returnContainedBlock body not read). The omega structure check treats it as passable (see below).

## Gap fill: omega structure check and glyphs
- OmegaStructureHandler#getStructureStabilityFactor(world, x, y, z, expLim, offset): flood fill over a (2*expLim+1)^3 box from the offset cell. A neighbour that is air or a blockSpectralContainer joins the fill; any other block is a wall and stops it. If the fill reaches the box edge (index 0 or 2*expLim), the function returns emptyParam (structure is open, no stability). Tally (lines 126-175): for each wall cell (-1), counts its neighbours that are inside the fill; a glyph block adds its own per-face stability (IStabilityGlyph, face count = that neighbour count) and, for enchantment glyphs, enchantability and enchantment level; any other wall adds the neighbour count. Result is OmegaStructureParameters(tally, enchantability, enchantmentLevel). Glyph numbers not read.
- BlockEnchantmentGlyph (IEnchantmentGlyph, a block, no TE): getAdditionalStabilityForFaceCount, getEnchantability and getEnchantmentLevel are per-meta values read from the block (numbers not read).
- BlockStabilityGlyph (IStabilityGlyph, a block, no TE): getAdditionalStabilityForFaceCount per meta (numbers not read); one stability1 icon.
- ItemEnchantmentGlyphBlock and ItemStabilityGlyphBlock: ItemBlock wrappers with meta names.

## Gap fill: routing ritual tick (RitualEffectItemRouting#performEffect, lines 30-168)
- Runs only when world time % 20 == 0, so once per second (20 ticks), never per tick.
- Four output buffer chests (getOutputBufferChestLocation 0-3) and four input buffer chests (getInputBufferChestLocation 0-3), at fixed offsets from the ritual stone.
- Each output chest: a run of OutputRoutingFocus items builds a RoutingFocusParadigm (position and facing per focus, logic per focus); the items after the run are the filter keys. A focus run after filters starts a new paradigm.
- Each input chest: each InputRoutingFocus names a source chest (its xyz) and a set direction. The source's slots are checked (ISidedInventory: only slots allowed on that side). A stack that matches a filter key (doesItemMatch) is inserted into the output chest, limited to paradigm.maximumAmount when above 0 (0 = unlimited) using the output's facing.
- Cost per refresh is in getCostPerRefresh (line 201-203), not read here. Essence is read at the start but not checked against the cost in this pass (not read).
- Routing focus limit: OutputRoutingFocus default stack limit (getDefaultStackLimit, line 114) and RoutingFocusLogicLimitDefault per the routing section above.

## Gap fill: harvest handler (BloodMagicHarvestHandler)
- canHandleBlock: four crops only: wheat (field_150464_aj), carrot (field_150459_bM), potato (field_150469_bN), nether wart (field_150388_bm).
- getHarvestMeta: ripe meta 7 for wheat, carrot and potato; 3 for nether wart.
- getSeedItem: wheat seeds, carrot, potato, nether wart item respectively; null otherwise.
- harvestAndPlant(world, x, y, z, block, meta): only when the block is handled and meta is ripe. Gets drops (fortune 0), removes one seed item from them (a stack of one is removed, a larger stack loses one). If no seed was in the drops nothing happens. If found: the block is broken (no drop), replaced with the seed's plant block and plant meta, and the remaining drops spawn as EntityItems. Returns false in every path, so the caller cannot tell it harvested.

## Gap fill: incense decay and commands
- Incense decay: not read (no decrement found in the incense classes; it is likely in an event hook, to be checked with onEntityUpdate).
- Commands: CommandBloodMagic holds a map of sub-commands (CommandBind, CommandUnbind, CommandSN); argument and permission bodies not read.

### items

# Blood Magic: item registry (slice: items)

Source: planning/mods/blood_rust.parts/items.json (166 entries; generated from it). Ids are snake_case of the registry name; `reg` is the original registry name (`:N` = meta of a group item). Sprites checked against the original textures/items folder; the corrected ones are in items.json.

| id | name | reg | Java class | max stack | sprite |
|---|---|---|---|---|---|
| weak_blood_orb | Weak Blood Orb | weakBloodOrb | EnergyBattery(5000) | 1 | AlchemicalWizardry:EnergyBattery |
| apprentice_blood_orb | Apprentice Blood Orb | apprenticeBloodOrb | ApprenticeBloodOrb(25000) | 1 | AlchemicalWizardry:ApprenticeBloodOrb |
| magicians_blood_orb | Magician's Blood Orb | magicianBloodOrb | MagicianBloodOrb(150000) | 1 | AlchemicalWizardry:MagicianBloodOrb |
| master_blood_orb | Master Blood Orb | masterBloodOrb | MasterBloodOrb(1000000) | 1 | AlchemicalWizardry:MasterBloodOrb |
| archmages_blood_orb | Archmage's Blood Orb | archmageBloodOrb | ArchmageBloodOrb(10000000) | 1 | AlchemicalWizardry:ArchmageBloodOrb |
| transcendent_blood_orb | Transcendent Blood Orb | transcendentBloodOrb | TranscendentBloodOrb(30000000) | 1 | AlchemicalWizardry:TranscendentBloodOrb |
| energy_blaster | Energy Blaster | energyBlaster | EnergyBlast | 1 | AlchemicalWizardry:EnergyBlaster_activated (passive AlchemicalWizardry:SheathedItem) |
| bound_blade | Bound Blade | energySword | EnergySword | 1 | AlchemicalWizardry:BoundSword_activated (passive AlchemicalWizardry:SheathedItem) |
| lava_crystal | Lava Crystal | lavaCrystal | LavaCrystal | 1 | AlchemicalWizardry:LavaCrystal |
| water_sigil | Water Sigil | waterSigil | SigilWater (extends ItemBucket) | 1 | AlchemicalWizardry:WaterSigil |
| lava_sigil | Lava Sigil | lavaSigil | SigilLava (extends ItemBucket) | 1 | AlchemicalWizardry:LavaSigil |
| void_sigil | Void Sigil | voidSigil | SigilVoid (extends ItemBucket) | 1 | AlchemicalWizardry:VoidSigil |
| blank_slate | Blank Slate | blankSlate | AWBaseItems | 64 | AlchemicalWizardry:BlankSlate |
| reinforced_slate | Reinforced Slate | reinforcedSlate | AWBaseItems | 64 | AlchemicalWizardry:ReinforcedSlate |
| imbued_slate | Imbued Slate | imbuedSlate | AWBaseItems | 64 | AlchemicalWizardry:InfusedSlate |
| demonic_slate | Demonic Slate | demonicSlate | AWBaseItems | 64 | AlchemicalWizardry:DemonSlate |
| sacrificial_knife | Sacrificial Knife | sacrificialKnife (field sacrificialDagger) | SacrificialDagger | 1 | AlchemicalWizardry:SacrificialDagger (passive AlchemicalWizardry:SheathedItem) |
| dagger_of_sacrifice | Dagger of Sacrifice | daggerOfSacrifice | DaggerOfSacrifice | 1 | AlchemicalWizardry:DaggerOfSacrifice |
| creative_sacrificial_knife | Creative Sacrificial Knife | creativeDagger | CreativeDagger | 1 | AlchemicalWizardry:SacrificialDagger (reused) |
| air_sigil | Air Sigil | airSigil | SigilAir (ArmourUpgrade, ISigil) | 1 | AlchemicalWizardry:AirSigil |
| sigil_of_the_fast_miner | Sigil of the Fast Miner | sigilOfTheFastMiner | SigilOfTheFastMiner | 1 | AlchemicalWizardry:MiningSigil_deactivated / MiningSigil_activated |
| sigil_of_elemental_affinity | Sigil of Elemental Affinity | sigilOfElementalAffinity | SigilOfElementalAffinity | 1 | AlchemicalWizardry:ElementalSigil_activated (passive AlchemicalWizardry:ElementalSigil_deactivated) |
| sigil_of_haste | Sigil of Haste | sigilOfHaste | SigilOfHaste | 1 | AlchemicalWizardry:HasteSigil_deactivated / HasteSigil_activated |
| sigil_of_holding | Sigil of Holding | sigilOfHolding | holding.SigilOfHolding (EnergyItems) | 1 | AlchemicalWizardry:SigilOfHolding |
| divination_sigil | Divination Sigil | divinationSigil | SigilDivination (IReagentManipulator, IBindable, ISigil) | 1 | AlchemicalWizardry:DivinationSigil |
| elemental_inscription_tool_water | Elemental Inscription Tool: Water | waterScribeTool | WaterScribeTool (ScribeTool(1)) | 1 | AlchemicalWizardry:WaterScribeTool |
| elemental_inscription_tool_fire | Elemental Inscription Tool: Fire | fireScribeTool | FireScribeTool (ScribeTool(2)) | 1 | AlchemicalWizardry:FireScribeTool |
| elemental_inscription_tool_earth | Elemental Inscription Tool: Earth | earthScribeTool | EarthScribeTool (ScribeTool(3)) | 1 | AlchemicalWizardry:EarthScribeTool |
| elemental_inscription_tool_air | Elemental Inscription Tool: Air | airScribeTool | AirScribeTool (ScribeTool, ctor arg not read) | 1 | AlchemicalWizardry:AirScribeTool |
| elemental_inscription_tool_dusk | Elemental Inscription Tool: Dusk | duskScribeTool | DuskScribeTool (ScribeTool(5)) | 1 | AlchemicalWizardry:DuskScribeTool |
| elemental_inscription_tool_dawn | Elemental Inscription Tool: Dawn | dawnScribeTool | DawnScribeTool (ScribeTool(6)) | 1 | AlchemicalWizardry:DawnScribeTool |
| bound_pickaxe | Bound Pickaxe | boundPickaxe | BoundPickaxe | 1 | AlchemicalWizardry:BoundPickaxe_activated / SheathedItem (passive) |
| bound_axe | Bound Axe | boundAxe | BoundAxe | 1 | AlchemicalWizardry:BoundAxe_activated / SheathedItem |
| bound_shovel | Bound Shovel | boundShovel | BoundShovel | 1 | AlchemicalWizardry:BoundShovel_activated / SheathedItem |
| bound_helmet | Bound Helmet | boundHelmet | BoundArmour(0) | 1 | AlchemicalWizardry:BoundHelmet (passive SheathedItem) |
| bound_plate | Bound Plate | boundPlate | BoundArmour(1) | 1 | AlchemicalWizardry:BoundPlate |
| bound_leggings | Bound Leggings | boundLeggings | BoundArmour(2) | 1 | AlchemicalWizardry:BoundLeggings |
| bound_boots | Bound Boots | boundBoots | BoundArmour(3) | 1 | AlchemicalWizardry:BoundBoots |
| water_omega_helmet | Water Omega Helmet | boundHelmetWater | OmegaArmourWater(0) | 1 | AlchemicalWizardry:OmegaHelmet_water (passive SheathedItem) |
| water_omega_plate | Water Omega Plate | boundPlateWater | OmegaArmourWater(1) | 1 | AlchemicalWizardry:OmegaPlate_water |
| water_omega_leggings | Water Omega Leggings | boundLeggingsWater | OmegaArmourWater(2) | 1 | AlchemicalWizardry:OmegaLeggings_water |
| water_omega_boots | Water Omega Boots | boundBootsWater | OmegaArmourWater(3) | 1 | AlchemicalWizardry:OmegaBoots_water |
| earth_omega_helmet | Earth Omega Helmet | boundHelmetEarth | OmegaArmourEarth(0) | 1 | AlchemicalWizardry:OmegaHelmet_earth (passive AlchemicalWizardry:SheathedItem) |
| earth_omega_plate | Earth Omega Plate | boundPlateEarth | OmegaArmourEarth(1) | 1 | AlchemicalWizardry:OmegaPlate_earth (passive AlchemicalWizardry:SheathedItem) |
| earth_omega_leggings | Earth Omega Leggings | boundLeggingsEarth | OmegaArmourEarth(2) | 1 | AlchemicalWizardry:OmegaLeggings_earth (passive AlchemicalWizardry:SheathedItem) |
| earth_omega_boots | Earth Omega Boots | boundBootsEarth | OmegaArmourEarth(3) | 1 | AlchemicalWizardry:OmegaBoots_earth (passive AlchemicalWizardry:SheathedItem) |
| wind_omega_helmet | Wind Omega Helmet | boundHelmetWind | OmegaArmourWind(0) | 1 | AlchemicalWizardry:OmegaHelmet_wind (passive AlchemicalWizardry:SheathedItem) |
| wind_omega_plate | Wind Omega Plate | boundPlateWind | OmegaArmourWind(1) | 1 | AlchemicalWizardry:OmegaPlate_wind (passive AlchemicalWizardry:SheathedItem) |
| wind_omega_leggings | Wind Omega Leggings | boundLeggingsWind | OmegaArmourWind(2) | 1 | AlchemicalWizardry:OmegaLeggings_wind (passive AlchemicalWizardry:SheathedItem) |
| wind_omega_boots | Wind Omega Boots | boundBootsWind | OmegaArmourWind(3) | 1 | AlchemicalWizardry:OmegaBoots_wind (passive AlchemicalWizardry:SheathedItem) |
| fire_omega_helmet | Fire Omega Helmet | boundHelmetFire | OmegaArmourFire(0) | 1 | AlchemicalWizardry:OmegaHelmet_fire (passive AlchemicalWizardry:SheathedItem) |
| fire_omega_plate | Fire Omega Plate | boundPlateFire | OmegaArmourFire(1) | 1 | AlchemicalWizardry:OmegaPlate_fire (passive AlchemicalWizardry:SheathedItem) |
| fire_omega_leggings | Fire Omega Leggings | boundLeggingsFire | OmegaArmourFire(2) | 1 | AlchemicalWizardry:OmegaLeggings_fire (passive AlchemicalWizardry:SheathedItem) |
| fire_omega_boots | Fire Omega Boots | boundBootsFire | OmegaArmourFire(3) | 1 | AlchemicalWizardry:OmegaBoots_fire (passive AlchemicalWizardry:SheathedItem) |
| weak_blood_shard | Weak Blood Shard | weakBloodShard | BloodShard | 64 | AlchemicalWizardry:WeakBloodShard |
| demon_blood_shard | Demon Blood Shard | demonBloodShard | BloodShard | 64 | AlchemicalWizardry:DemonBloodShard |
| sigil_of_the_green_grove | Sigil of the Green Grove | growthSigil | SigilOfGrowth | 1 | AlchemicalWizardry:GrowthSigil_deactivated / GrowthSigil_activated |
| unbound_crystal | Unbound Crystal | blankSpell | BlankSpell | 1 | AlchemicalWizardry:BlankSpell |
| potion_flask | Potion Flask | alchemyFlask | potion.AlchemyFlask | 1 | AlchemicalWizardry:PotionFlask |
| standard_binding_agent | Standard Binding Agent | standardBindingAgent | potion.StandardBindingAgent | 64 | AlchemicalWizardry:StandardBindingAgent |
| mundane_power_catalyst | Mundane Power Catalyst | mundanePowerCatalyst | potion.MundanePowerCatalyst (super(1)) | none | AlchemicalWizardry:MundanePowerCatalyst |
| average_power_catalyst | Average Power Catalyst | averagePowerCatalyst | potion.AveragePowerCatalyst (super(2)) | none | AlchemicalWizardry:AveragePowerCatalyst |
| greater_power_catalyst | Greater Power Catalyst | greaterPowerCatalyst | potion.GreaterPowerCatalyst (super(3)) | none | AlchemicalWizardry:GreaterPowerCatalyst |
| mundane_lengthening_catalyst | Mundane Lengthening Catalyst | mundaneLengtheningCatalyst | potion.MundaneLengtheningCatalyst (super(1)) | none | AlchemicalWizardry:MundaneLengtheningCatalyst |
| average_lengthening_catalyst | Average Lengthening Catalyst | averageLengtheningCatalyst | potion.AverageLengtheningCatalyst | none | AlchemicalWizardry:AverageLengtheningCatalyst |
| greater_lengthening_catalyst | Greater Lengthening Catalyst | greaterLengtheningCatalyst | potion.GreaterLengtheningCatalyst | none | AlchemicalWizardry:GreaterLengtheningCatalyst |
| incendium | Incendium | incendium | potion.AlchemyReagent | 64 | AlchemicalWizardry:Incendium |
| magicales | Magicales | magicales | potion.AlchemyReagent | 64 | AlchemicalWizardry:Magicales |
| sanctus | Sanctus | sanctus | potion.AlchemyReagent | 64 | AlchemicalWizardry:Sanctus |
| aether | Aether | aether | potion.AlchemyReagent | 64 | AlchemicalWizardry:Aether |
| simple_catalyst | Simple Catalyst | simpleCatalyst | potion.AlchemyReagent | 64 | AlchemicalWizardry:SimpleCatalyst |
| crepitous | Crepitous | crepitous | potion.AlchemyReagent | 64 | AlchemicalWizardry:Crepitous |
| crystallos | Crystallos | crystallos | potion.AlchemyReagent | 64 | AlchemicalWizardry:Crystallos |
| terrae | Terrae | terrae | potion.AlchemyReagent | 64 | AlchemicalWizardry:Terrae |
| aquasalus | Aquasalus | aquasalus | potion.AlchemyReagent | 64 | AlchemicalWizardry:Aquasalus |
| tenebrae | Tenebrae | tennebrae | potion.AlchemyReagent | 64 | AlchemicalWizardry:Tennebrae |
| sigil_of_the_whirlwind | Sigil of the Whirlwind | sigilOfWind | SigilOfWind | 1 | AlchemicalWizardry:WindSigil_deactivated / WindSigil_activated |
| teleposition_focus | Teleposition Focus | telepositionFocus | TelepositionFocus(1) | 1 | AlchemicalWizardry:TeleposerFocus |
| enhanced_teleposition_focus | Enhanced Teleposition Focus | enhancedTelepositionFocus | EnhancedTelepositionFocus (focus level 2) | 1 | AlchemicalWizardry:EnhancedTeleposerFocus |
| reinforced_teleposition_focus | Reinforced Teleposition Focus | reinforcedTelepositionFocus | ReinforcedTelepositionFocus (focus level 3) | 1 | AlchemicalWizardry:ReinforcedTeleposerFocus |
| demonic_teleposition_focus | Demonic Teleposition Focus | demonicTelepositionFocus | DemonicTelepositionFocus (focus level 4) | 1 | AlchemicalWizardry:DemonicTeleposerFocus |
| sigil_of_the_phantom_bridge | Sigil of the Phantom Bridge | sigilOfTheBridge | SigilOfTheBridge | 1 | AlchemicalWizardry:BridgeSigil_deactivated / BridgeSigil_activated |
| armour_inhibitor | Armour Inhibitor | armourInhibitor | ArmourInhibitor | 1 | AlchemicalWizardry:ArmourInhibitor_deactivated / ArmourInhibitor_activated |
| orb_of_testing | Orb of Testing | creativeFiller (unlocalized cheatyItem) | CheatyItem | 1 | AlchemicalWizardry:EnergyBattery (shared) |
| demon_crystal | Demon Crystal | demonPlacer | DemonPlacer | 1 | AlchemicalWizardry:DemonPlacer |
| weak_filling_agent | Weak Filling Agent | weakFillingAgent | potion.WeakFillingAgent | none | AlchemicalWizardry:WeakFillingAgent |
| standard_filling_agent | Standard Filling Agent | standardFillingAgent | potion.StandardFillingAgent | none | AlchemicalWizardry:StandardFillingAgent |
| enhanced_filling_agent | Enhanced Filling Agent | enhancedFillingAgent | potion.EnhancedFillingAgent | none | AlchemicalWizardry:EnhancedFillingAgent |
| weak_binding_agent | Weak Binding Agent | weakBindingAgent | WeakBindingAgent (class not read) | none | AlchemicalWizardry:WeakBindingAgent |
| ritual_diviner | Ritual Diviner | itemRitualDiviner (unlocalized ritualDiviner) | ItemRitualDiviner | 1 | AlchemicalWizardry:RitualDiviner |
| sigil_of_magnetism | Sigil of Magnetism | sigilOfMagnetism | SigilOfMagnetism (IHolding) | 1 | AlchemicalWizardry:SigilOfMagnetism_deactivated / SigilOfMagnetism_activated |
| key_of_binding | Key of Binding | itemKeyOfDiablo | ItemDiabloKey | 1 | AlchemicalWizardry:DiabloKey |
| energy_bazooka | Energy Bazooka | energyBazooka | EnergyBazooka | 1 | AlchemicalWizardry:EnergyBazooka_activated (passive AlchemicalWizardry:SheathedItem) |
| sigil_of_the_blood_lamp | Sigil of the Blood Lamp | itemBloodLightSigil (unlocalized bloodLightSigil) | SigilBloodLight | 1 | AlchemicalWizardry:BloodLightSigil |
| complex_spell_crystal | Complex Spell Crystal | itemComplexSpellCrystal | ItemComplexSpellCrystal | 1 | AlchemicalWizardry:ComplexCrystal |
| sigil_of_supression | Sigil of Supression | sigilOfSupression | SigilOfSupression | 1 | AlchemicalWizardry:SigilOfSupression_deactivated / SigilOfSupression_activated |
| sigil_of_ender_severance | Sigil of Ender Severance | sigilOfEnderSeverance | SigilOfEnderSeverance (IHolding) | 1 | AlchemicalWizardry:SigilOfSeverance_deactivated / SigilOfSeverance_activated |
| itemfluidsigil | (blank: lang en_US empty) | itemFluidSigil | SigilFluid (IFluidContainerItem) | 1 | AlchemicalWizardry:WaterSigil |
| sigil_of_sight | Sigil of Sight | itemSeerSigil | SigilSeer (IHolding, ArmourUpgrade) | 1 | AlchemicalWizardry:SeerSigil |
| dynamic_mace | Dynamic Mace | customTool (unlocalized multiTool) | ItemSpellMultiTool | none | AlchemicalWizardry:BoundTool |
| bucket_of_life | Bucket of Life | bucketLife | LifeBucket(ModBlocks.blockLifeEssence) | 1 | AlchemicalWizardry:LifeBucket |
| combinational_catalyst | Combinational Catalyst | itemCombinationalCatalyst | potion.CombinationalCatalyst | none | AlchemicalWizardry:CombinationalCatalyst |
| alchemic_router | Alchemic Router | itemAttunedCrystal | ItemAttunedCrystal | 1 | AlchemicalWizardry:AttunedCrystal1 (body) / AttunedCrystal2 (label) |
| alchemic_segmenter | Alchemic Segmenter | itemTankSegmenter | ItemTankSegmenter | 1 | AlchemicalWizardry:TankSegmenter1 (body) / TankSegmenter2 (label) |
| alchemic_cleanser | Alchemic Cleanser | itemDestinationClearer (unlocalized destinationClearer) | ItemDestinationClearer | 1 | AlchemicalWizardry:TankClearer |
| blood_letters_pack | Blood Letter's Pack | itemBloodPack | ItemBloodLetterPack (ArmorMaterial.CHAIN, armour type 0) | 1 | AlchemicalWizardry:BloodPack (plateIcon) |
| harvest_goddess_sigil | Harvest Goddess Sigil | itemHarvestSigil | SigilHarvest | 1 | AlchemicalWizardry:HarvestGoddessSigil_deactivated (active HarvestGoddessSigil_activated) |
| sigil_of_compression | Sigil of Compression | itemCompressionSigil | SigilPackRat | 1 | AlchemicalWizardry:CompressionSigil_deactivated / CompressionSigil_activated |
| sigil_of_the_assassin | Sigil of the Assassin | itemAssassinSigil | SigilOfTheAssassin | 1 | AlchemicalWizardry:WaterSigil |
| ritual_dismantler | Ritual Dismantler | ritualDismantler | ItemRitualDismantler | 1 | AlchemicalWizardry:ritual_dismantler |
| input_routing_focus | Input Routing Focus | inputRoutingFocus | InputRoutingFocus (class not read) | none | AlchemicalWizardry:InputRoutingFocus |
| weak_activation_crystal | Weak Activation Crystal | activationCrystal:0 | not read | 1 | AlchemicalWizardry:activationCrystalWeak |
| awakened_activation_crystal | Awakened Activation Crystal | activationCrystal:1 | not read | 1 | AlchemicalWizardry:activationCrystalAwakened |
| creative_activation_crystal | Creative Activation Crystal | activationCrystal:2 | not read | 1 | AlchemicalWizardry:activationCrystalCreative |
| default_output_routing_focus | Default Output Routing Focus | outputRoutingFocus:0 | not read | 1 | AlchemicalWizardry:OutputRoutingFocus |
| output_routing_focus_moditem | Output Routing Focus (ModItem) | outputRoutingFocus:1 | not read | 1 | AlchemicalWizardry:OutputRoutingFocusModItems |
| output_routing_focus_ignore_meta | Output Routing Focus (Ignore Meta) | outputRoutingFocus:2 | not read | 1 | AlchemicalWizardry:OutputRoutingFocusIgnMeta |
| output_routing_focus_matchnbt | Output Routing Focus (MatchNBT) | outputRoutingFocus:3 | not read | 1 | AlchemicalWizardry:OutputRoutingFocusMatchNBT |
| output_routing_focus_global | Output Routing Focus (Global) | outputRoutingFocus:4 | not read | 1 | AlchemicalWizardry:OutputRoutingFocusGlobal |
| quartz_rod | Quartz Rod | bloodMagicBaseItems:0 | not read | 64 | AlchemicalWizardry:baseItemQuartzRod |
| empty_core | Empty Core | bloodMagicBaseItems:1 | not read | 64 | AlchemicalWizardry:baseItemEmptyCore |
| magicales_cable | Magicales Cable | bloodMagicBaseItems:2 | not read | 64 | AlchemicalWizardry:baseItemMagicalesCable |
| wooden_brace | Wooden Brace | bloodMagicBaseItems:3 | not read | 64 | AlchemicalWizardry:baseItemWoodBrace |
| stone_brace | Stone Brace | bloodMagicBaseItems:4 | not read | 64 | AlchemicalWizardry:baseItemStoneBrace |
| projectile_core | Projectile Core | bloodMagicBaseItems:5 | not read | 64 | AlchemicalWizardry:baseItemProjectileCore |
| self_core | Self Core | bloodMagicBaseItems:6 | not read | 64 | AlchemicalWizardry:baseItemSelfCore |
| melee_core | Melee Core | bloodMagicBaseItems:7 | not read | 64 | AlchemicalWizardry:baseItemMeleeCore |
| tool_core | Tool Core | bloodMagicBaseItems:8 | not read | 64 | AlchemicalWizardry:baseItemToolCore |
| paradigm_plate | Paradigm Plate | bloodMagicBaseItems:9 | not read | 64 | AlchemicalWizardry:baseItemParadigmBackPlate |
| output_spell_cable | Output Spell Cable | bloodMagicBaseItems:10 | not read | 64 | AlchemicalWizardry:baseItemOutputCable |
| input_spell_cable | Input Spell Cable | bloodMagicBaseItems:11 | not read | 64 | AlchemicalWizardry:baseItemInputCable |
| fire_core | Fire Core | bloodMagicBaseItems:12 | not read | 64 | AlchemicalWizardry:baseItemFlameCore |
| icy_core | Icy Core | bloodMagicBaseItems:13 | not read | 64 | AlchemicalWizardry:baseItemIcyCore |
| gusty_core | Gusty Core | bloodMagicBaseItems:14 | not read | 64 | AlchemicalWizardry:baseItemGustCore |
| earthen_core | Earthen Core | bloodMagicBaseItems:15 | not read | 64 | AlchemicalWizardry:baseItemEarthenCore |
| cracked_runic_plate | Cracked Runic Plate | bloodMagicBaseItems:16 | not read | 64 | AlchemicalWizardry:baseItemCrackedRunicPlate |
| runic_plate | Runic Plate | bloodMagicBaseItems:17 | not read | 64 | AlchemicalWizardry:baseItemRunicPlate |
| imbued_runic_plate | Imbued Runic Plate | bloodMagicBaseItems:18 | not read | 64 | AlchemicalWizardry:baseItemScribedRunicPlate |
| unattuned_core | Unattuned Core | bloodMagicBaseItems:19 | not read | 64 | AlchemicalWizardry:baseItemDefaultCore |
| offensive_core | Offensive Core | bloodMagicBaseItems:20 | not read | 64 | AlchemicalWizardry:baseItemOffensiveCore |
| defensive_core | Defensive Core | bloodMagicBaseItems:21 | not read | 64 | AlchemicalWizardry:baseItemDefensiveCore |
| environmental_core | Environmental Core | bloodMagicBaseItems:22 | not read | 64 | AlchemicalWizardry:baseItemEnvironmentalCore |
| power_core | Power Core | bloodMagicBaseItems:23 | not read | 64 | AlchemicalWizardry:baseItemPowerCore |
| reduction_core | Reduction Core | bloodMagicBaseItems:24 | not read | 64 | AlchemicalWizardry:baseItemCostCore |
| potency_core | Potency Core | bloodMagicBaseItems:25 | not read | 64 | AlchemicalWizardry:baseItemPotencyCore |
| obsidian_brace | Obsidian Brace | bloodMagicBaseItems:26 | not read | 64 | AlchemicalWizardry:baseItemObsidianBrace |
| ethereal_slate | Ethereal Slate | bloodMagicBaseItems:27 | not read | 64 | AlchemicalWizardry:baseItemEtherealSlate |
| life_shard | Life Shard | bloodMagicBaseItems:28 | not read | 64 | AlchemicalWizardry:baseItemLifeShard |
| soul_shard | Soul Shard | bloodMagicBaseItems:29 | not read | 64 | AlchemicalWizardry:baseItemSoulShard |
| living_brace | Living Brace | bloodMagicBaseItems:30 | not read | 64 | AlchemicalWizardry:baseItemLifeBrace |
| soul_runic_plate | Soul Runic Plate | bloodMagicBaseItems:31 | not read | 64 | AlchemicalWizardry:baseItemSoulRunicPlate |
| ender_shard | Ender Shard | bloodMagicBaseItems:32 | not read | 64 | AlchemicalWizardry:baseItemEnderShard |
| offensa | Offensa | bloodMagicBaseAlchemyItems:0 | not read | 64 | AlchemicalWizardry:baseAlchemyItemOffensa |
| praesidium | Praesidium | bloodMagicBaseAlchemyItems:1 | not read | 64 | AlchemicalWizardry:baseAlchemyItemPraesidium |
| orbis_terrae | Orbis Terrae | bloodMagicBaseAlchemyItems:2 | not read | 64 | AlchemicalWizardry:baseAlchemyItemOrbisTerrae |
| strengthened_catalyst | Strengthened Catalyst | bloodMagicBaseAlchemyItems:3 | not read | 64 | AlchemicalWizardry:baseAlchemyItemStrengthenedCatalyst |
| concentrated_catalyst | Concentrated Catalyst | bloodMagicBaseAlchemyItems:4 | not read | 64 | AlchemicalWizardry:baseAlchemyItemConcentratedCatalyst |
| fractured_bone | Fractured Bone | bloodMagicBaseAlchemyItems:5 | not read | 64 | AlchemicalWizardry:baseAlchemyItemFracturedBone |
| virtus | Virtus | bloodMagicBaseAlchemyItems:6 | not read | 64 | AlchemicalWizardry:baseAlchemyItemVirtus |
| reductus | Reductus | bloodMagicBaseAlchemyItems:7 | not read | 64 | AlchemicalWizardry:baseAlchemyItemReductus |
| potentia | Potentia | bloodMagicBaseAlchemyItems:8 | not read | 64 | AlchemicalWizardry:baseAlchemyItemPotentia |
| wood_ash | Wood Ash | bloodMagicIncenseItem:0 | not read | 64 | AlchemicalWizardry:baseIncenseItemWoodash |
| byrrus | Byrrus | bloodMagicIncenseItem:1 | not read | 64 | AlchemicalWizardry:baseIncenseItem (base icon; no baseIncenseItemByrrus file) |
| livens | Livens | bloodMagicIncenseItem:2 | not read | 64 | AlchemicalWizardry:baseIncenseItem (base icon; no baseIncenseItemLivens file) |
| viridis | Viridis | bloodMagicIncenseItem:3 | not read | 64 | AlchemicalWizardry:baseIncenseItem (base icon; no baseIncenseItemViridis file) |
| purpura | Purpura | bloodMagicIncenseItem:4 | not read | 64 | AlchemicalWizardry:baseIncenseItem (base icon; no baseIncenseItemPurpura file) |

## Notes
- Group entries bloodMagicBaseItems, bloodMagicBaseAlchemyItems: already absent from items.json; every meta (base 0-32, alchemy 0-8, incense 0-4) is its own item.
- itemfluidsigil: en_US.lang and de_DE.lang both have `item.itemFluidSigil.name=` empty; the class name was not read. Name left blank.
- Sprites corrected: sigil_of_elemental_affinity uses ElementalSigil_activated/deactivated (SigilOfElementalAffinity.java:49-50); the four incense items other than Woodash use baseIncenseItem (ItemIncense.java:36-42, only baseIncenseItemWoodash exists).
- Runic plate (baseItems meta 16 in the alchemy recipe, AlchemicalWizardry.java:1966): recipe output stack count 1.
- Alchemic router, segmenter, cleanser: IReagentManipulator; see items.json attributes. Orbs: EnergyBattery.getContainerItem returns the same stack and hasContainerItem is true (EnergyBattery.java:158-164), so an orb is kept as a remainder.

### recipes

# Blood Magic 1.3.3-17 (1.7.10): crafting recipes, smelting, fuel, loot, bindings, compression

Source: `WayofTime.alchemicalWizardry.AlchemicalWizardry` `preInit` (529-598), `load` (601-2354, read in full), `postInit` (2357-2457), `initBindingRecipes` (3031-3039), `initCompressionHandlers` (3177-3183); `DemonVillageLootRegistry#init`; `AlchemicalWizardryFuelHandler#getBurnTime`; `ShapedBloodOrbRecipe`, `ShapelessBloodOrbRecipe`; `BaseCompressionHandler`, `AdvancedCompressionHandler`. Machine-readable copy: `recipes.json` (same folder).

Not in this slice (other agents): altar recipes (`AltarRecipeRegistry` in `initAltarRecipes`), alchemy chemistry (`AlchemyRecipeRegistry` in `load` lines 1201-1433, 1965-1970, 2241-2347 and `initAlchemyPotionRecipes`), summoning (`SummoningRegistry`), rituals (`initRituals`), reagents.

## Crafting table: plain shaped (GameRegistry.addRecipe, exact ItemStacks)
69 entries in `recipes.json` with type `shaped`. Ingredients are exact (`ItemStack`), with the meta given (`:32767` = any meta). Notable: the transcendent orb in the stability glyph and the two enchantment glyphs is a plain ItemStack, so only meta 0 of the transcendent orb matches. Lava sigil (`lava_crystal` exact), the three routing focus outputs, the spell cables and cores, the teleposer, arcane pedestal and plinth, the incense crucible, alchemic calcinator, crystal belljar, alchemy relay, ritual dismantler, and the attuned router/segmenter/cleanser are plain.

## Crafting table: orb-aware shaped (ShapedBloodOrbRecipe)
48 entries, type `orb_shaped`. Cells marked `orb>=N` take any blood orb whose level is at least N.

Match (`ShapedBloodOrbRecipe#func_77569_a`, `checkMatch`):
- The 3x3 grid is tried at each offset (x, y in 0..3-size), and also mirrored (left-right) unless `setMirrored(false)`; the recipe is found anywhere in the grid.
- Orb cell (`target` is an Integer N): the grid cell must hold an `IBloodOrb` with `getOrbLevel() >= N`. A higher-tier orb works. An orb cell does not care about the orb's NBT or charge.
- Item cell (ItemStack): `OreDictionary.itemMatches(target, slot, false)`.
- Empty cell: the grid cell must be empty.
- The orb's level: weak 1, apprentice 2, magician 3, master 4, archmage 5, transcendent 6 (set in each class's constructor; `EnergyBattery` sets 1, the subclasses override).

Orb recipes by required level: level 1 (weak): lava crystal, water sigil, blood rune 0, divination sigil, imperfect ritual stone; level 2 (apprentice): void sigil, air sigil, mining sigil, rune of sacrifice, rune of self-sacrifice, seer sigil, ritual stone (x4), growth sigil, spell table; level 3 (magician): blood rune 1 and 2, master ritual stone, elemental affinity sigil, holding sigil, armour forge, phantom bridge, magnetism sigil, blood lamp sigil, all magician cores; level 4 (master): blood rune 3 (cell `orb>=1` also), blood rune 4, haste, whirlwind, suppression, ender severance, compression sigil, power/cost/potency cores; level 5 (archmage): acceleration rune, energy bazooka, harvest sigil.

Orb consumption: the recipe classes do not override the remaining-items step, and the port's grid returns the orb through Forge's container-item path only if the orb class supplies one. `EnergyBattery` has `getContainerItem` (line 158) and `hasContainerItem` (162), bodies not read. The orb stays in the grid: the container item is the same stack (see the item notes).

## Crafting table: shapeless
- Plain shapeless (10): ender shard (weak blood shard + ender pearl -> 8 ender shard), large bloodstone brick (weak blood shard + stone -> 32), alchemy flask (flask + glass bottle + redstone + glowstone dust), reinforced and demonic teleposition focus, dye bone meal (fractured bone -> 5 dye:15), three skull variants (vanilla skull ids not resolved), and the mail order catalogue (CONDITIONAL on guideapi).
- Orb shapeless (1): `ShapelessBloodOrbRecipe`: master blood orb (level 4) + weak blood shard + imbued slate -> 5 weak blood shard. Matching: each `Integer` requirement must match a distinct grid stack with orb level >= N; every other grid stack must match a requirement; no extra items.

## Smelting
None. `GameRegistry.addSmelting` does not occur in `preInit`, `load` or `postInit`.

## Fuel (AlchemicalWizardryFuelHandler#getBurnTime)
- Lava crystal (`lava_crystal`) burns 200 ticks when `LavaCrystal#hasEnoughEssence(fuel)` is true (class not read).
- Otherwise it burns 0 and, if the stack has an `ownerName` NBT and the owner is online, the owner gets a potion effect (`Potion.field_76431_k`, 80 ticks; the potion is not named here).
- Every other item burns 0.

## Dungeon loot
ChestGenHooks (added in `load` 1602-1615, for `dungeonChest`): weights are config values not read (`<name>DungeonChance / 5`).
- standard binding agent, min 1 max 3.
- mundane and average and greater power catalyst; mundane, average and greater lengthening catalyst: min 1 max 1 each.
`DemonVillageLootRegistry#init` (called in `postInit`): tier 1 list gets the vanilla `dungeonChest` and `pyramidDesertyChest` items, plus life shard (baseItems 28) and soul shard (baseItems 29), each min 1 max 2 weight 5. `populateChest(tier)` is not read.

## Binding (BindingRegistry, `initBindingRecipes`)
- Always: diamond pickaxe -> bound pickaxe, diamond axe -> bound axe, diamond shovel -> bound shovel, diamond sword -> bound blade (energySword), apprentice blood orb -> energy blaster.
- Potato -> baked potato.
- `UnbindingRegistry.addAllUnbindingRecipesFromBinding()` derives the reverse list (not read).
- CONDITIONAL on Thaumcraft (postInit): goggles (ItemApi `itemGoggles`) -> sanguine helmet; Thaumcraft thaumium chestplate, leggings, boots -> sanguine robe, pants, boots (only if the input is non-null).

## Block compression (CompressionRegistry, initCompressionHandlers)
- BaseCompressionHandler: 4 glowstone dust -> 1 glowstone block, leftover 64.
- BaseCompressionHandler: 4 `minecraft:snowball` -> 1 `minecraft:snow_block`, leftover 8.
- AdvancedCompressionHandler: for any stack with a 2x2 (4 items) or 3x3 (9 items) storage-block recipe from `StorageBlockCraftingManager#addStorageBlockRecipes` (not read), compress if the inventory holds at least a full stack of the item plus its threshold (2x2 is tried before 3x3; 4 or 9 items are taken); the item threshold for cobblestone is 64 (`registerItemThreshold`), 0 for every other item.
- The sigil of compression (`SigilPackRat`, `itemCompressionSigil`) is the consumer that calls `CompressionRegistry#compressInventory`; its class is not read.

## Vanilla names
See `vanilla_names` in `recipes.json`. Resolved (sure): diamond, obsidian, glass, iron ingot, gold ingot, stone, lava bucket, water bucket, bucket, glowstone, glowstone dust, redstone, iron block, magma cream, string, furnace, sugar, feather, ghast tear, iron pickaxe, iron axe, iron shovel, sapling, sugar cane, gold nugget, gunpowder, cobblestone, wool, log, bone, diamond block, ender pearl, ender eye, book, paper, blaze powder, blaze rod, emerald, stick, quartz, sand, dirt, coal block, glass bottle, potion, coal, packed ice, ice, TNT, skull.
Also resolved for the altar table (`altar.md`): `field_151045_i` diamond, `field_151166_bC` emerald, `field_150340_R` gold block, `field_150402_ci` coal block, `field_151079_bi` ender pearl, `field_150343_Z` obsidian, `field_151133_ar` bucket, `field_150426_aN` glowstone, `field_151064_bs` magma cream, `field_151073_bk` ghast tear, `field_151069_bo` glass bottle, `field_151068_bn` potion, `field_150348_b` stone, `field_151008_G` feather, `field_151044_h` coal.
Left as field names (not sure): `field_151145_ak`, `field_151027_R`, `field_151032_g`, `field_151031_f`, `field_151075_bm`, `field_151116_aA`, `field_151078_bh`, `field_151106_aX`, `field_151013_M`, `field_150322_A`, `field_150376_bx`, `field_150429_aA`, `field_150478_aa`, `field_150331_J`, `field_150462_ai`, `field_150333_U`, `field_150425_aM`, `field_151126_ay`, `field_151174_bG`, `field_151168_bH`, `field_151144_bL` (beyond the skull meta), `field_150335_W`.

## Not read
- Bodies of `LavaCrystal#hasEnoughEssence`, `EnergyBattery#getContainerItem/hasContainerItem`, `StorageBlockCraftingManager`, `ArmourForge.initializeRecipes`, `ItemIncense.registerIncenseRecipes`, `TEPlinth.initialize`, `DemonVillageLootRegistry#populateChest`, the config chance fields, and the event hook that would return an orb.

### rituals_a

# Blood Magic rituals A: framework, registration table, AW001-AW018

Source: BloodMagic-1.7.10-1.3.3-17 decompiled (never committed). Read: the methods named below only. Anything not listed is "not read".

## Framework

- **Stone types** (`RitualComponent`): 0 blank, 1 water, 2 fire, 3 earth, 4 air, 5 dusk, 6 dawn. A rune block matches when its meta equals the stone type (`RitualStone#isRuneType`: `meta == runeType`). A tile entity implementing `ITileRitualStone` may match instead. Either one passing is enough.
- **Layout**: each component is `[x, y, z, type]` relative to the master stone. `y` is never rotated. Rotation by direction (`RitualComponent#getX(dir)`, `getZ(dir)`): dir 2 gives `(-z, x)`, dir 3 gives `(-x, -z)`, dir 4 gives `(z, -x)`, any other value gives `(x, z)`.
- **Check** (`Rituals#checkDirectionOfRitualValid`): every component's block at master + rotated offset must be a matching rune; any miss returns false. `checkRitualIsValid` is true when `getDirectionOfRitual` (not read) returns a direction other than -1. The `IRitualStone` branch passes the master `y` to `isRuneType`, not `y + dy`; stock `RitualStone` ignores `y`, so no effect.
- **Crystal** (`ActivationCrystal#getCrystalLevel`): meta 0 gives level 1, meta 1 gives level 2, meta 2 and up gives `Integer.MAX_VALUE`. A ritual runs only if its tier <= the crystal level (`Rituals#canCrystalActivate`). Tier 1 rituals take any crystal; tier 2 rituals need meta 1 or higher.
- **Activation** (`TEMasterStone#activateRitual`, server side only), in order: `checkValidRitual` returns the key, or "" gives "nothing happened"; `RitualActivatedEvent` (cancelled or DENY gives "something stopped you"); crystal tier too low gives "crystal vibrates"; owner essence below `getCostForActivation` gives "you feel a pull"; `Rituals.startRitual` (the effect's `startRitual`, default true) false gives "ritual resists you"; `SoulNetworkHandler.syphonFromNetwork` of the activation cost, 0 drained gives "something stopped you" and return. Then any running ritual is broken with ACTIVATE, and the stone sets `cooldown = getInitialCooldown`, `var1 = 0`, the key, `LocalRitualStorage`, `isActive = true`, `isRunning = true`, and `direction`. Twelve particle bursts play.
- **Tick** (`TEMasterStone#func_145845_h`): `runningTime` moves 0 to 100 for animation. While active, every 100 world ticks (`worldTime % 100 == 0`, `worldTime = time % 24000`) the layout is re-checked; if broken: `onRitualBroken(BREAK_STONE)`, active off, key cleared, return. Redstone power: if the stone was running, `onRitualBroken(REDSTONE)` and `isRunning = false` (paused, not cleared; it resumes when power ends). Otherwise `performRitual` runs every tick.
- **Perform**: `performRitual` calls `Rituals#performEffect`, which posts `RitualRunEvent` (DENY skips it), then `effect.performEffect(stone)`.
- **Payment**: the activation cost is drained once at activation. Each effect pays `getCostPerRefresh()` from the owner's network when it acts (`syphonFromNetwork`). Most effects first test essence: below the cost, they call `causeNauseaToPlayer` and do nothing. Gating per effect is listed below.
- **Stop**: `useOnRitualBroken` gives `onRitualBroken(BREAK_MRS)` (the caller is not read). `RitualStopEvent` exists (not read).
- **Cooldown**: `Rituals#getInitialCooldown` returns `effect.getInitialCooldown()` (base 0). Used by the stone as `cooldown`.
- **Costs**: `Rituals#getCostForActivation` returns `actCost`. `RitualEffect#getCostPerRefresh` returns `ritualCostX[1]`; activation is `ritualCostX[0]` (`BloodMagicConfiguration#syncConfig`, default pairs below).
- **Base class** (`RitualEffect`): abstract `performEffect(IMasterRitualStone)`, abstract `getCostPerRefresh()`, abstract `getRitualComponentList()`. `startRitual` returns true, `onRitualBroken` does nothing, `getInitialCooldown` returns 0, `canDrainReagent(stone, reagent, amount, doDrain)` drains through the stone's `drain` (true when the stone returns at least `amount`), `getNewLocalStorage` returns `LocalRitualStorage`. The base class has no radius, speed, range or cost-modifier helpers: each effect declares its own (below).
- **Per-effect helpers (not on the base class)**: `RitualEffectGrowth#getSpeedForReagents(terrae, orbisTerrae)`: orbis and terrae 10, orbis only 15, terrae only 20, neither 30. `RitualEffectMagnetic#getRadiusForReagents(terrae, orbisTerrae)`: terrae and orbis 31, terrae only 7, orbis only 12, neither 3. `RitualEffectFeatheredEarth#getHorizontalRangeForReagent(terrae, orbisTerrae)`: terrae and orbis 64, orbis only 45, terrae only 30, neither 20. `RitualEffectSupression#getRadiusForReagents(aether, aquasalus)`: both 30, aether only 20, aquasalus only 15, neither 10. `RitualEffectSupression#getCostModifier(block)` returns 1 for every block. `RitualEffectHarvest#getRadiusForModifierBlock(block)`: null 4, block at `field_150484_ah` 15, `field_150340_R` 10, `field_150339_S` 6, else 4. `RitualEffectEvaporation#getRadiusForModifierBlock(block)`: null 10, `field_150484_ah` 30, `field_150340_R` 20, `field_150339_S` 15, else 10. (The `field_` names are the obfuscated Block fields; their Minecraft names are not read.) Helpers add rune offsets: `addOffsetRunes(list, off1, off2, y, rune)` adds 8 points `(±off1,y,±off2)`, `(±off2,y,±off1)`; `addCornerRunes(list, off1, y, rune)` adds the 4 corners `(±off1,y,±off1)`; `addParallelRunes(list, off1, y, rune)` adds `(±off1,y,0)`, `(0,y,±off1)`.
- **Period**: the stone calls the effect every game tick while running, so the period is 1 tick unless the effect gates on world time (noted per ritual).
- **Diviner** (`ItemRitualDiviner`; read: `func_77648_a` 127-150, `placeRitualStoneAtMasterStone` 152-215, `onEntitySwing` 281-294, `rotateRituals` 296-306):
  - Use on a block: owner check; `placeRitualStoneAtMasterStone` first. If it returns true, the clicked position is stored (`setStoredLocation`) and the use succeeds. If not: a ritual or master stone block, or sneaking, returns false; otherwise (server only) `cycleDirection` and the chat line "tuned to" + `getNameForDirection`.
  - Placement (only when the clicked block is a `TEMasterStone`; the ritual is the current key; `getRitualList` null gives false): the first ritual stone item in the player's inventory is found (creative skips the item). Components are visited in list order. Air at the rotated spot: if the player has a stone (or is creative) and `type > maxMetaData + maxRuneDisplacement` the spot is refused (particle 200, return true); else a stone is removed (not in creative), then `EnergyItems.syphonBatteries(stack, player, getEnergyUsed())`; on success the rune block `ritualStone` is set with meta = type. One rune per use. A non-air spot that is not `ritualStone`: particle 0, return true. A `ritualStone` with the wrong meta: `syphonBatteries`; if the type exceeds the cap, particle 200; else meta set, return true. Correct spots are skipped. No change found: false.
  - Cost: `getEnergyUsed()` (defined on the `EnergyItems` base or the item, not read). Known defect in the Java: the stone is removed from the inventory before `syphonBatteries` is tested, so a failed syphon consumes a stone and places nothing (the code then returns true).
  - Cycling: sneak + swing (`onEntitySwing`, `checkAndSetItemOwner`) calls `rotateRituals(false)` (previous key via `getPreviousRitualKey`); `rotateRituals` voids the stored location, then sets the next or previous key, and on the client shows the ritual name. The `rotateRituals(true)` caller (not read). `cycleDirection` / `getDirection` / `setDirection` store the direction on the stack (`getNameForDirection` names it). `maxMetaData` (ctor, 35-41): value not read. Stored location and max rune displacement are stack NBT (`getMaxRuneDisplacement`, `setMaxRuneDisplacement`).
- **Imperfect ritual stone**: `ImperfectRitualStone#func_149727_a` (activate) not read.

## Registration table (`AlchemicalWizardry#initRituals`, costs from `BloodMagicConfiguration#syncConfig`)

Columns: key, crystal tier, activation LP, refresh LP, English name. Costs are the config defaults.

| # | key | tier | activation | refresh | name |
|---|---|---|---|---|---|
| 001 | AW001Water | 1 | 500 | 25 | Ritual of the Full Spring |
| 002 | AW002Lava | 1 | 10000 | 500 | Serenade of the Nether |
| 003 | AW003GreenGrove | 1 | 1000 | 20 | Ritual of the Green Grove |
| 004 | AW004Interdiction | 1 | 1000 | 1 | Interdiction Ritual |
| 005 | AW005Containment | 1 | 2000 | 1 | Ritual of Containment |
| 006 | AW006Binding | 1 | 5000 | 0 | Ritual of Binding |
| 007 | AW007Unbinding | 1 | 30000 | 0 | Ritual of Unbinding |
| 008 | AW008HighJump | 1 | 1000 | 5 | Ritual of the High Jump |
| 009 | AW009Magnetism | 1 | 5000 | 50 | Ritual of Magnetism |
| 010 | AW010Crusher | 1 | 2500 | 7 | Ritual of the Crusher |
| 011 | AW011Speed | 1 | 1000 | 5 | Ritual of Speed |
| 012 | AW012AnimalGrowth | 1 | 10000 | 2 | Ritual of the Shepherd |
| 013 | AW013Suffering | 1 | 50000 | 2 | Well of Suffering |
| 014 | AW014Regen | 1 | 25000 | 20 | Ritual of Regeneration |
| 015 | AW015FeatheredKnife | 1 | 50000 | 20 | Ritual of the Feathered Knife |
| 016 | AW016FeatheredEarth | 2 | 100000 | 0 | Ritual of the Feathered Earth |
| 017 | AW017Gaia | 2 | 1000000 | 0 | Ritual of Gaia's Transformation |
| 018 | AW018Condor | 2 | 1000000 | 0 | Reverence of the Condor |
| 019 | AW019FallingTower | 2 | 1000000 | 0 | Mark of the Falling Tower |
| 020 | AW020BalladOfAlchemy | 1 | 20000 | 10 | Ballad of Alchemy |
| 021 | AW021Expulsion | 1 | 1000000 | 1000 | Aura of Expulsion |
| 022 | AW022Supression | 1 | 10000 | 2 | Dome of Supression |
| 023 | AW023Zephyr | 1 | 25000 | 5 | Call of the Zephyr |
| 024 | AW024Harvest | 1 | 20000 | 20 | Reap of the Harvest Moon |
| 025 | AW025Conduit | 2 | 2000000 | 0 | Cry of the Eternal Soul |
| 026 | AW026Ellipsoid | 1 | 25000 | 0 | Focus of the Ellipsoid |
| 027 | AW027Evaporation | 1 | 20000 | 0 | Song of Evaporation |
| 028 | AW028SpawnWard | 1 | 150000 | 15 | Ward of Sacrosanctity |
| 029 | AW029VeilOfEvil | 1 | 150000 | 20 | Veil of Evil |
| 030 | AW030FullStomach | 1 | 100000 | 100 | Requiem of the Satiated Stomach |
| 031 | AW031Convocation | 2 (10 if the creative-only demon flag is set) | 15000000 | 0 | Convocation of the Damned |
| 032 | AW032Symmetry | 2 | 15000000 | 0 | Symmetry of the Omega |
| 033 | AW033Stalling | 2 | 15000000 | 5000 | Duet of the Fused Souls |
| 034 | AW034Crafting | 1 | 15000 | 10 | Rhythm of the Beating Anvil |
| 035 | AW035PhantomHands | 1 | 10000 | 0 | Orchestra of the Phantom Hands |
| 036 | AW036SphereIsland | 2 | 10000 | 0 | Blood of the New Moon |

Rows 019 to 036 are listed for the table only; their effects belong to the other agent.

## AW001 to AW018

Each effect is `performEffect` (every tick). Refresh = `getCostPerRefresh()`.

### AW001 Ritual of the Full Spring (Water), tier 1
- Layout: `[[-1,0,1,1],[-1,0,-1,1],[1,0,-1,1],[1,0,1,1]]` (four water runes at the corners of a 3x3 square, y 0).
- Reagents: aquasalus (5 per soil hit) hydrates soil in x ±4, y ±3, z ±4 (`SpellHelper.hydrateSoil`). Offensa (20 per target) gives Drowning (100 ticks, level 0) to living entities in range 10 (not the owner); reductus (2 per drain, once per 100 ticks, only players) spares players. Sanctus (5 per use) lets it fill fluid handlers above with 1000 mB water. Crystallos (10 per freeze) freezes water in x,y,z ±2 (or 1 in 100 chance on solid ground).
- Above (y+1): if air, the stone places water there (10 particle bursts, refresh drained); if a fluid tile above, it fills 1000 mB (needs sanctus, drains refresh). Below essence refresh: nausea.

### AW002 Serenade of the Nether (Lava), tier 1
- Layout: `[[1,0,0,2],[-1,0,0,2],[0,0,1,2],[0,0,-1,2]]` (fire runes).
- Offensa 50 and network essence 1000 needed to act. Range 5 living entities (not the owner): Fire Fuse (100 ticks, level 0), drains offensa 50 and syphons 1000. Reductus (5) spares players except drain every 100 ticks.
- Above: air gives lava at y+1 (refresh drained); fluid tile needs sanctus 20 and fills 1000 mB. Below refresh: nausea.

### AW003 Ritual of the Green Grove (growth), tier 1
- Layout: `[[1,0,0,1],[-1,0,0,1],[0,0,1,1],[0,0,-1,1],[-1,0,1,3],[1,0,1,3],[-1,0,-1,3],[1,0,-1,3]]` (water at the four axis points, earth at the four corners).
- Needs essence >= 9 x refresh (else nausea). Speed set by `getSpeedForReagents(terrae, orbisTerrae)` (30 neither, 20 terrae, 15 orbis, 10 both); the effect runs only when `worldTime % speed == 0`.
- Aquasalus (10 per hit) hydrates soil at y+1 within range 1, or 4 with virtus. Each plant or growable (IPlantable or IGrowable) at y+2 within range 1 (4 with virtus) is `updateTick`ed (particles). Terrae 20 and orbis terrae 20 are drained once per tick with growth, virtus 10. Syphons refresh times the number of plants grown.

### AW004 Interdiction Ritual (air), tier 1
- Layout: `[[1,0,0,4],[-1,0,0,4],[0,0,1,4],[0,0,-1,4],[-1,0,1,4],[1,0,1,4],[-1,0,-1,4],[1,0,-1,4]]` (air runes, a 3x3 ring without centre).
- Essence below refresh: nausea. Otherwise, living entities within 5 (horizontal and vertical) get velocity `0.1 * offset` from the stone (pushed away), fall damage cleared. Owner players are skipped unless magicales (1 per player) is present, which also sets their speed. Aether (1): dropped items within radius 5 are pushed the same way, draining aether 1 every 10 ticks.
- Syphons refresh on even ticks when anything was pushed.

### AW005 Ritual of Containment (earth), tier 1
- Layout: `[[1,0,0,3],[-1,0,0,3],[0,0,1,3],[0,0,-1,3],[2,0,2,3],[2,0,-2,3],[-2,0,2,3],[-2,0,-2,3],[1,5,0,3],[-1,5,0,3],[0,5,1,3],[0,5,-1,3],[2,5,2,3],[2,5,-2,3],[-2,5,2,3],[-2,5,-2,3]]` (earth runes on the floor and a ceiling at y 5).
- Essence below refresh: nausea. Range 5, or 10 with terrae. Non-player living entities are pulled toward (x+0.5, y+3, z+0.5) with factor -0.05 and fall damage cleared. Magicales (10 per entity) gives Planar Binding (100 ticks). Crepitous (1) makes creepers' fuse 2 and clears their target. Syphons refresh on even ticks when anything moved.

### AW006 Ritual of Binding (binding), tier 1: performEffect and layout read, rest not read
- Layout: `[[3,0,0,2],[-3,0,0,2],[0,0,3,2],[0,0,-3,2],[2,0,2,4],[-2,0,2,4],[2,0,-2,4],[-2,0,-2,4],[4,2,0,1],[-4,2,0,1],[0,2,4,1],[0,2,-4,1],[3,2,3,3],[3,2,-3,3],[-3,2,3,3],[-3,2,-3,3],[4,1,0,0],[-4,1,0,0],[0,1,4,0],[0,1,-4,0],[3,1,3,0],[3,1,-3,0],[-3,1,3,0],[-3,1,-3,0]]` (fire, air, water and earth runes, with blanks at y 1).
- Refresh 0. Phase 0 (var1 == 0): an item on the block y+1 that `BindingRegistry.isRequiredItemValid` accepts sets `var1 = index + 1`, consumes one item, strikes lightning, and reduces `cooldown` by 1. Otherwise 1 in 10 particle bursts. Phase 1 (var1 != 0): `cooldown` drops by 1 each tick, 1 in 20 chance lightning at one of 8 points around the stone (y+3). When `cooldown <= 0`, the output from `BindingRegistry.getOutputForIndex(var1 - 1)` drops at y+1 and the stone is set inactive.
- Essence below refresh (0, so only when essence is 0): the owner gets Nausea (`Potion.field_76431_k`, 80 ticks). The initial cooldown override and the other members: not read.

### AW007 Ritual of Unbinding (unbinding), tier 1
- Layout: `[[-2,0,0,4],[2,0,0,4],[0,0,2,4],[0,0,-2,4],[-2,0,-2,3],[-2,0,-3,3],[-3,0,-2,3],[2,0,-2,3],[2,0,-3,3],[3,0,-2,3],[-2,0,2,3],[-2,0,3,3],[-3,0,2,3],[2,0,2,3],[2,0,3,3],[3,0,2,3],[3,1,3,0],[3,1,-3,0],[-3,1,-3,0],[-3,1,3,0],[3,2,3,0],[3,2,-3,0],[-3,2,-3,0],[-3,2,3,0],[3,3,3,2],[3,3,-3,2],[-3,3,-3,2],[-3,3,3,2],[-5,0,0,2],[5,0,0,2],[0,0,5,2],[0,0,-5,2]]` (air at the cross, earth in the floor blocks, blank runes at y 1 and y 2, fire at the top corners and at the four outer points).
- Cost: refresh 0 (`ritualCostUnbinding[1]`); activation 30000.
- Essence below refresh: nausea. Otherwise scans dropped items on y+1 in the 1x1 column (AABB `x..x+1, y+1..y+2, z..z+1`):
  - an item that is `IBindable` with an owner and sanctus 1000 is unowned: 4 lightning bolts at 5 blocks out, owner cleared, sanctus drained, stone set inactive (ends the ritual).
  - a bound helmet, plate, leggings or boots: `var1` 5, 8, 7, 4. Those are consumed (lightning), each internal item drops, and a Blood Socket stack (5, 8, 7, 4) drops; stone set inactive.
  - an item `UnbindingRegistry.isRequiredItemValid` accepts: `var1 = index + 9`; the next branch (var1 >= 9) consumes it, lightning, drops `UnbindingRegistry.getOutputForIndex` items, stone set inactive.
  - Refresh is syphoned once when a drop happened. Particles 1 in 10 ticks.

### AW008 Ritual of the High Jump (jumping), tier 1
- Layout: for y in -1, 0, 1: `[1,y,1,4],[-1,y,1,4],[-1,y,-1,4],[1,y,-1,4]` (12 air runes: the four corners of a 3x3 column, three layers).
- Every tick. Range 0.5 around `(x+0.5, y+1.5, z+0.5)`: living entities in that small box (the stone's upper layer). Refresh cost times the count; if essence is short, nausea.
- Each entity that is not sneaking gets `motionY = 1.5` (3.0 with aether, which is drained 10 per entity). Fall distance cleared. Players get their speed set from the server. Terrae (10 per entity) gives Feather Fall (100 ticks, level 0). Syphon refresh times the number lifted.

### AW009 Ritual of Magnetism (magnetism), tier 1
- Layout: `[[1,0,1,3],[1,0,-1,3],[-1,0,1,3],[-1,0,-1,3],[2,1,0,3],[0,1,2,3],[-2,1,0,3],[0,1,-2,3],[2,1,2,4],[2,1,-2,4],[-2,1,2,4],[-2,1,-2,4],[2,2,0,2],[0,2,2,2],[-2,2,0,2],[0,2,-2,2]]` (earth at the floor, air at y 1, fire at y 2).
- Period: every 10 ticks if potentia (10) is present, else every 40 ticks (`worldTime % period == 0`).
- Radius from `getRadiusForReagents(terrae, orbisTerrae)` (3 neither, 7 terrae, 12 orbis, 31 both). Essence below refresh: nausea.
- Finds the first empty block in the 3x3 area at y+1..y+3 (the replace spot), then scans the ore cursor (`getLastPosition`, a per-ritual tag) over the square of `radius` at y-1 (or the saved y) for an ore (`isBlockOre`). On a hit, `BlockTeleposer.swapBlocks` moves the ore into the replace spot, syphons refresh, drains potentia/terrae/orbis terrae 10 each, and saves the cursor. Otherwise it saves the cursor and returns.

### AW010 Ritual of the Crusher (crushing), tier 1
- Layout: `[[0,0,1,3],[1,0,0,3],[0,0,-1,3],[-1,0,0,3],[2,0,0,2],[0,0,2,2],[-2,0,0,2],[0,0,-2,2],[2,0,2,5],[2,0,-2,5],[-2,0,2,5],[-2,0,-2,5],[2,1,0,4],[-2,1,0,4],[0,1,2,4],[0,1,-2,4]]` (earth inner ring, fire outer ring, dusk corners, air at y 1).
- Cost: refresh 7; activation 2500.
- Acts only when `worldTime % 10 == 5`. Needs an `IInventory` on y+1 with an empty slot. Essence below refresh: nausea.
- Scans y-3..y-1 over the 3x3 column under the stone; the first block that is not air, not fluid, not the ritual stone or master stone, and has hardness != -1 is taken: crystallos (10) gives silk touch (drops the block itself), orbis terrae, potentia and virtus add fortune levels. Its drops go into the inventory above (overflow spills at y+2). Incendium (10 each drop) smelts drops via `transformToNewItem`. Orbis terrae, potentia, virtus are drained 10 each on a drop. The block is removed, the endermen sound plays, and refresh is syphoned. One block per cycle.

### AW011 Ritual of Speed (leap, `RitualEffectLeap`), tier 1
- Layout: `[[0,0,-2,5],[1,0,-1,4],[-1,0,-1,4],[2,0,0,4],[-2,0,0,4],[2,0,1,4],[-2,0,1,4],[2,0,2,4],[-2,0,2,4]]` (dusk at the front, air on the sides).
- Cost: refresh 5, activation 1000. Period: every tick (no world-time gate).
- Entities: `SpellHelper.getLivingEntitiesInRange` at the stone centre (x+0.5, y+0.5, z+0.5), range 2.0 horizontal and vertical. Essence below refresh x count: nausea. Else each reagent (aether, terrae, reductus, tenebrae, sanctus) is tested at 10 once; a reagent test is ANDed per entity, so one short entity disables that reagent for the rest of the run.
- Per entity that is NOT sneaking: `motionY` 0.6 with terrae else 1.2; horizontal `speed` 6.0 with aether else 3.0. Direction (stone `getDirection`): 1 gives (0, -speed), 2 gives (speed, 0), 3 gives (0, -speed) (same as 1 in the Java), 4 gives (-speed, 0). Players get `SpellHelper.setPlayerSpeedFromServer`; others get the velocity set directly. `fall distance` cleared.
- Tenebrae or sanctus (non-players only): when sanctus and the entity is not a baby, or tenebrae and it is a baby, the entity is skipped (`continue`: no launch, no further drains). Otherwise it is launched and tenebrae 10 / sanctus 10 are drained for it. (The Java `continue` also skips the aether, terrae, reductus and flag lines for that entity.)
- Per launched or lifted entity: aether 10 drained if still held, terrae 10 if still held; reductus 10 drained with a custom Feather Fall potion (60 ticks, level 0) if the entity lacks that effect. Refresh syphoned x count of entities acted on (sneaking entities are skipped and do not count).

### AW017 Ritual of Gaia's Transformation (Gaia, `RitualEffectBiomeChanger`), tier 2
- Layout: 116 runes, copied from `getRitualComponentList` (lines 251-366 of `RitualEffectBiomeChanger`). It is a large ring of radius 10 with a spoke pattern on each side; the JSON has every entry.
- Cost: refresh 0 (`ritualCostGaia[1]`); activation 1000000. Essence check: essence below refresh 0 never happens, so the nausea branch is effectively dead; a missing owner player returns silently.
- Cooldown branch (`cooldown > 0`): cooldown minus 1 each tick; 1 in 15 chance of a lightning bolt at a random block in x-1..x+1, y+1, z-1..z+1.
- Action (cooldown 0): a 21x21 flood fill (range 10) from the centre over the grid at y+1, stopping at the blood stone brick blocks (`largeBloodStoneBrick`, `bloodStoneBrick`); the enclosed area is the region to change.
- Plinths: the eight tiles at (x+i, y, z+j) with (i,j) != (0,0) that are `TEPlinth`, slot 0 item. Consumed items (plinth cleared, lightning at the plinth): ItemBlock `field_150354_m` humidity -0.1; `field_150368_y` humidity +0.4; `field_150322_A` humidity -0.2; `field_150424_aL` humidity -0.4; `field_150402_ci` temperature +0.2; `field_150432_aD` temperature -0.4; `field_150433_aE` temperature -0.2; `field_150325_L` adds (meta + 1) to the biome skip. Items: `Items.field_151100_aR` meta 4 humidity +0.1; `field_151129_at` temperature +0.4; `field_151131_as` humidity +0.2; `field_151044_h` temperature +0.1; `field_151126_ay` temperature -0.1. (The second `field_150354_m` humidity -0.1 branch is unreachable: the first one catches it.) The Blocks/Items are named only by obfuscated fields; their Minecraft names are not read.
- Biome pick: temperature and humidity start at 0.5, are clamped to 0..2 on each biome test; the first biome (from `BiomeGenBase` list) with |rainfall - humidity| < 0.1 and |temp - temperature| < 0.1 is taken, skipping `biomeSkip` matches first; no match gives biome id 1. Each flagged cell's chunk biome byte is set to that id (index `moduZ * 16 + moduX`, the local coords mod 16). Then refresh 0 syphoned and the stone set inactive: one transformation per activation.
- The initial cooldown override (if any) and the 4 method names beyond `performEffect` (lines 1-29 and 237-369) are not read.

### AW012 Ritual of the Shepherd (animal growth), tier 1
- Layout: `[[0,0,2,5],[2,0,0,5],[0,0,-2,5],[-2,0,0,5],[0,0,1,1],[1,0,0,1],[0,0,-1,1],[-1,0,0,1],[1,0,2,3],[-1,0,2,3],[1,0,-2,3],[-1,0,-2,3],[2,0,1,4],[2,0,-1,4],[-2,0,1,4],[-2,0,-1,4]]`.
- Period: every 20 ticks (`worldTime % 20 == 0`). Box: `x..x+1, y+1..y+3, z..z+1` grown 2 blocks horizontally.
- Essence below refresh x count of `EntityAgeable` in the box: nausea. Babies (age < 0) get `func_110195_a(5)` (setter name not identified), counted. Reductus (1 per animal) on an adult with a breeding cooldown (age > 0) lowers the cooldown by 40 ticks, counted. Syphons refresh x count.
- Virtus (10) plus 50 LP from network: an adult breedable animal in the box with a matching item in an inventory at y+1 (or y-1) consumes one item, goes into love (`func_146082_f(null)`), drains virtus 10, syphons 50.


### AW013 Well of Suffering (suffering), tier 1
- Layout: `[[1,0,1,2],[-1,0,1,2],[1,0,-1,2],[-1,0,-1,2],[2,-1,2,2],[2,-1,-2,2],[-2,-1,2,2],[-2,-1,-2,2],[0,-1,2,3],[2,-1,0,3],[0,-1,-2,3],[-2,-1,0,3],[-3,-1,-3,5],[3,-1,-3,5],[-3,-1,3,5],[3,-1,3,5],[2,-1,4,1],[4,-1,2,1],[-2,-1,4,1],[4,-1,-2,1],[2,-1,-4,1],[-4,-1,2,1],[-2,-1,-4,1],[-4,-1,-2,1],[1,0,4,1],[4,0,1,1],[1,0,-4,1],[-4,0,1,1],[-1,0,4,1],[4,0,-1,1],[-1,0,-4,1],[-4,0,-1,1],[4,1,0,4],[0,1,4,4],[-4,1,0,4],[0,1,-4,4]]`.
- Cost: refresh 2; activation 50000. Period: every 25 ticks (`worldTime % 25 == 0`).
- Needs a `IBloodAltar` tile in x ±5, z ±5, y -10..+10 from the stone (the last one found is used). Without one, nothing happens.
- Victims: living, alive, non-player entities in the box x..x+1, y..y+1, z..z+1 grown 10 horizontally and 10 vertically (20 with potentia, drained 10 per cycle). Entities whose class is in `AlchemicalWizardry.wellBlacklist` are skipped. Essence below refresh x count: nausea.
- Each victim takes damage (a damage source not identified; 2.0 with offensa, which costs 3 per hit, else 1.0). Tenebrae (5 per hit) doubles the altar value. `altar.sacrificialDaggerCall(10 x (2 if tenebrae) x (2 if offensa), true)` per hit. Refresh is syphoned times the hits.

### AW014 Ritual of Regeneration (regen), tier 1
- Layout: 44 runes, copied from `getRitualComponentList`: `[[4,0,0,4],[5,0,-1,4],[5,0,1,4],[-4,0,0,4],[-5,0,-1,4],[-5,0,1,4],[0,0,4,2],[-1,0,5,2],[1,0,5,2],[0,0,-4,2],[-1,0,-5,2],[1,0,-5,2],[3,0,5,1],[5,0,3,1],[3,0,-5,1],[5,0,-3,1],[-3,0,5,1],[-5,0,3,1],[-3,0,-5,1],[-5,0,-3,1],[-3,0,-3,5],[-3,0,3,5],[3,0,-3,5],[3,0,3,5],[4,0,5,3],[4,-1,5,3],[5,0,4,3],[5,-1,4,3],[5,0,5,3],[4,0,-5,3],[4,-1,-5,3],[5,0,-4,3],[5,-1,-4,3],[5,0,-5,3],[-4,0,5,3],[-4,-1,5,3],[-5,0,4,3],[-5,-1,4,3],[-5,0,5,3],[-4,0,-5,3],[-4,-1,-5,3],[-5,0,-4,3],[-5,-1,-4,3],[-5,0,-5,3]]`.
- Cost: refresh 20; activation 25000. Period: every 50 ticks (`worldTime % 50 == 0`).
- Range 15 horizontal and vertical (x3 = 45 with praesidium, 2 per cycle). Each living entity in range is worth 10 (player) or 1 (other); essence below refresh x cost x count: nausea. Cost per entity is 3x refresh with virtus (10 per cycle).
- Each living entity below max health (minus 0.1) with no stronger or longer Regeneration (`Potion.field_76428_l`, id 10) gets Regeneration for 52 ticks, level 0 (level 1 with virtus). With reductus (10 per heal) only players are healed. Refresh syphoned for the total count.

### AW015 Ritual of the Feathered Knife (feathered knife), tier 1
- Layout: `[[1,0,0,5],[-1,0,0,5],[0,0,1,5],[0,0,-1,5],[2,-1,0,1],[-2,-1,0,1],[0,-1,2,1],[0,-1,-2,1],[1,-1,1,4],[1,-1,-1,4],[-1,-1,1,4],[-1,-1,-1,4],[4,-1,2,2],[2,-1,4,2],[-4,-1,2,2],[2,-1,-4,2],[4,-1,-2,2],[-2,-1,4,2],[-4,-1,-2,2],[-2,-1,-4,2],[4,0,2,3],[2,0,4,3],[-4,0,2,3],[2,0,-4,3],[4,0,-2,3],[-2,0,4,3],[-4,0,-2,3],[-2,0,-4,3],[4,0,3,3],[3,0,4,3],[-4,0,3,3],[3,0,-4,3],[4,0,-3,3],[-3,0,4,3],[-4,0,-3,3],[-3,0,-4,3],[3,0,3,4],[3,0,-3,4],[-3,0,3,4],[-3,0,-3,4]]`.
- Cost: refresh 20; activation 50000. Period: 10 ticks with potentia (drained 5 per cycle), else 20 ticks.
- Needs an `IBloodAltar` in x ±5, z ±5, y -10..+10. Players within 8 (reductus, 3 per cycle) or 15 horizontal and 8 or 20 vertical. Each player above the threshold (0.7 of max health with sanctus 5 per use, else 0.3) loses 1 HP and adds `sacrificialDaggerCall(100, false)`. Magicales (2) restricts to the owner and stops after one player. Refresh x hits, syphoned.


### AW016 Ritual of the Feathered Earth (feathered earth), tier 2
- Layout: 40 runes from `getRitualComponentList` (earth and air at y 0, dusk and fire ring at y 4-5 over the 4 corners; see the JSON).
- Cost: refresh 0; activation 100000. Period: every tick.
- If the cooldown is above 0: four lightning bolts at (x±4, y+5, z±4), cooldown set to 0. Range horizontal from terrae or orbis terrae (`getHorizontalRangeForReagent`: 20 neither, 30 terrae, 45 orbis, 64 both), vertical 60 with aether, else 30. Every living entity in the box gets its fall distance cleared. Refresh is syphoned per entity. Every 10 ticks, terrae, orbis terrae and aether (1 each) drain once if the ritual touched anything.
- Essence below refresh x entities: nausea.

### AW017 Ritual of Gaia's Transformation (Gaia), tier 2: layout read, effect not read
- Layout: 116 runes, copied from `getRitualComponentList` (lines 251-366 of `RitualEffectBiomeChanger`). It is a large ring of radius 10 with a spoke pattern on each side; the JSON has every entry.
- Cost: refresh 0 (`ritualCostGaia[1]`); activation 1000000.
- `performEffect` (lines 30-236) not read: the biome change is not described here.

### AW018 Reverence of the Condor (flight), tier 2
- Layout: 88 runes; the loops `i = 2..4` and `i = -1..1` are expanded in the JSON.
- Cost: refresh 0 (`ritualCostCondor[1]`); activation 1000000. Period: every tick (reagent drain every 50 ticks).
- Box x±20, z±20, from y 0 to 256 (the full column; the ±30 vertical range is overwritten by the clamp). Players in the box: essence below refresh x players gives nausea. Otherwise each player (only the owner if reductus, 5 drained every 50 ticks) gets the custom Flight potion for 600 ticks with aether (10 drained every 50 ticks), else 20 ticks, level 0. Refresh syphoned per player.

### rituals_b

# Blood Magic rituals AW019-AW036 (slice b)

Source: AlchemicalWizardry#initRituals (key, crystal level, name); BloodMagicConfiguration#syncConfig (costs as [activation, refresh] LP). Period: the framework calls `performEffect` every tick while the stone runs (`TEMasterStone#func_145845_h` -> `performRitual`, read); each effect gates itself, stated per ritual below ("Period: not read" where the body was not opened). Layout entries are [x, y, z, type]; the type meaning is not read. Helper expansions: addCornerRunes, addOffsetRunes, addParallelRunes from RitualEffect (read).

### AW019FallingTower
- Name: Mark of the Falling Tower; crystal 2; cost 1000000 / 0 LP
- Period: every tick; the stone's cooldown is reset to 0 each run (`RitualEffectSummonMeteor`, 23-81 read). Meteor at (x+0.5, 257, z+0.5) with vy -1.
- Effect: Each refresh: essence < refresh cost gives the owner an 80-tick potion (field_76431_k; name not confirmed) and stops. Otherwise takes the first EntityItem in the column above the stone (x..x+1, y+1..y+2) that is a valid paradigm item, spawns an EntityMeteor at (x+0.5, 257, z+0.5) with that paradigm id falling at vy=-1, consumes the item, sets the stone inactive. Terrae, orbis terrae, crystallos, incendium and tenebrae each drain 1000 if present and set the matching meteor flag. Refresh cost syphoned on the non-nausea branch.
- Layout: 108 components (full list in rituals_b.json)

### AW020BalladOfAlchemy
- Name: Ballad of Alchemy; crystal 1; cost 20000 / 10 LP
- Effect: Essence < 6x refresh: nausea. Else reads the altar at (x,y+1,z) slot 0, finds AlchemyRecipeRegistry recipe, finds a TEWritingTable on N/S/E/W with inventories on the other sides. Potentia 2 (if present) sets table acceleration 5 and drains 2 while working. Moves table output slot 6 into the output inventory and refills table slots 1..5 from the input inventories. Every 10 ticks with nothing moved, refills recipe items from input inventory 1 (branch past line 215 not read).
- Class `RitualEffectAutoAlchemy` (this is AW020's body; there is no separate Crafting body here). `fillToOne = true` and `potentiaDrain = 2` are constants. Lines 215-308 (read): for each recipe slot i with a non-null recipe item, if alchemy-altar slot i+1 is empty (or matches with count < 1), scan input inventory 1 for a matching stack (`areItemStacksEqualWithWildcard`; for a sided inventory the take-side test `func_102008_b` with DOWN must pass). Take one item: an empty slot gets a copy of the recipe stack with count 1; a filled empty slot gets count +1. Input count -1 (cleared at 0). One slot per run (break). If nothing moved and input inventory 2 exists, the same scan runs on input 2 without the side or slot-accept test. If anything moved: block updates at (x, y, z+-1) and (x+-1, y, z), then refresh x flag syphoned. `areItemStacksEqualWithWildcard(recipe, compared)`: `recipe.isItemEqual(compared)` or meta 32767 on the recipe with the same item.
- Layout: 16 components (full list in rituals_b.json)

### AW021Expulsion
- Name: Aura of Expulsion; crystal 1; cost 1000000 / 1000 LP
- Period: every tick (`RitualEffectExpulsion` 36-135 read). Flags: a non-owner, non-creative player with no owned bindable item in the block above is teleported (the `break` exits to the teleport); owner or creative players are skipped.
- Effect: Essence < refresh cost: nausea. Else range 25 (50 with potentia), teleport distance 100 (300 with virtus). Owner and creative players are never moved. Other players are teleported randomly unless the block above (IInventory) holds a bindable item owned by them. If any moved: virtus 10 and potentia 10 drained if present, refresh cost syphoned. Tenebrae 5 with network >= 1000: non-player living entities in range are teleported the same way; if any moved, virtus 10, potentia 10, tenebrae 5 drained and 1000 syphoned.
- Layout: 48 components (full list in rituals_b.json)

### AW022Supression
- Name: Dome of Supression; crystal 1; cost 10000 / 2 LP
- Period: every tick (`RitualEffectSupression` 25-83 read). Effect: block below sets cost modifier (`getCostModifier` returns 1 for every block) and radius (`getRadiusForReagents`: aether and aquasalus 30; aether only 20; aquasalus only 15; neither 10). Aquasalus 15 and aether 15 reagents are tested once per run and drained every 100 world ticks. Each run covers one horizontal layer (j = worldTime % (2r+1) - r) of the sphere while the shell is full; while `var1 < radius + 1` the whole sphere is covered and `var1` grows one step per run. Each run replaces fluid blocks and spectral containers inside a sphere with TESpectralContainer (duration 3 x master radius); radius grows one step per run up to full. Essence < refresh x cost modifier: nausea. Syphons refresh x cost modifier per run.
- Layout: 12 components (full list in rituals_b.json)

### AW023Zephyr
- Name: Call of the Zephyr; crystal 1; cost 25000 / 5 LP
- Period: every tick (`RitualEffectItemSuction` 24-76 read). Effect: needs an IInventory above (x,y+1,z) with slots. Essence < refresh x 100: nausea. Else pulls EntityItems within 10 blocks into that inventory (insert DOWN). Reductus 1 (if present) gates pickup: item only taken once its age >= 60 ticks, drains 1 per item. Syphons refresh x min(count, 100) when count > 0.
- Layout: 12 components (full list in rituals_b.json)

### AW024Harvest
- Name: Reap of the Harvest Moon; crystal 1; cost 20000 / 20 LP
- Period: see Effect (the earlier read recorded every 5 ticks; not re-opened here).
- Effect: Essence < refresh x 100: owner gets an 80-tick potion. Else every 5 world ticks (the period is as stated in the earlier read; `performEffect` body not opened here): range from the modifier block below (`getRadiusForModifierBlock`: null 4, `field_150484_ah` 15, `field_150340_R` 10, `field_150339_S` 6, else 4), vertical +-4; calls HarvestRegistry.harvestBlock on each position, max 100 per run. Syphons refresh x min(100, harvested).
- Layout: 24 components (full list in rituals_b.json)

### AW025Conduit
- Name: Cry of the Eternal Soul; crystal 2; cost 2000000 / 0 LP
- Effect: Every tick (no time gate; `RitualEffectLifeConduit#performEffect` 20-66). Scans x+-5, z+-5, y-10..+10 (2541 cells, no break): the last IBloodAltar in scan order is taken; if it is not an IFluidHandler nothing happens. Owner player (name match) within 15 horizontal and 20 vertical: fill = min(essence/2, altar.fill(life essence 10000, simulate)); the fill is then applied; if owner health > 2 and fill > 0, owner health is set to 2 (lowered only); syphons 2 x fill (0 when nothing fills). No nausea branch. Port: the 2541-cell scan is an area scan, budget it per tick.
- Layout: 76 components (full list in rituals_b.json)

### AW026Ellipsoid
- Name: Focus of the Ellipsoid; crystal 1; cost 25000 / 0 LP
- Period: every tick, no world-time gate (`RitualEffectEllipsoid` 25-160 read). Cost 5 essence per placed block. Effect: needs an IInventory above with >= 3 slots: stack sizes in slots 0,1,2 give xSize, ySize, zSize. Essence < 5: owner potion 80 ticks. Else takes ItemBlocks from the inventory below (y-1) and places them into air cells of an ellipsoid shell (between inner and outer boundaries), up to 10 cells per run, 5 essence each, resuming from a stored last position.
- Layout: 36 components (full list in rituals_b.json)

### AW027Evaporation
- Name: Song of Evaporation; crystal 1; cost 20000 / 0 LP
- Effect: Essence < 0 never true, so always active. Period: every tick (`RitualEffectEvaporation` 21-127 read). Range from the block below (`getRadiusForModifierBlock`: null 10, `field_150484_ah` 30, `field_150340_R` 20, `field_150339_S` 15, else 10). Flood-fills from the centre through air and spectral-container cells inside a (2r+1) cube; removes every spectral container reached; syphons refresh cost once and sets the stone inactive (one shot).
- Layout: 36 components (full list in rituals_b.json)

### AW028SpawnWard
- Name: Ward of Sacrosanctity; crystal 1; cost 150000 / 15 LP
- Effect: Essence < refresh: nausea. Else registers this stone in AlchemicalWizardryEventHooks.respawnMap for its dimension with range 32 horizontal / 32 vertical (replacing an old entry at the same coords); syphons refresh cost each run. Consumer (read): `AlchemicalWizardryEventHooks#onLivingSpawnEvent` (CheckSpawn, lines 253-322). For `EntityMob` only: the map entry for the spawn's dimension is used if the stone at the coords is a running `TEMasterStone` whose current ritual is `AW028SpawnWard`; a spawn with x, z in (cx-r, cx+r) and y in (cy-v, cy+v) gets its result moved one step toward denial (ALLOW becomes DEFAULT, DEFAULT becomes DENY, DENY stays). Entries whose stone is gone or not running with that ritual are removed. Not the same map as `onPlayerRespawnEvent` (which only gives the Soul Fray potion, 6000 ticks, when `respawnWithDebuff` is set): the name is misleading and that handler does not read the map. performEffect (`RitualEffectSpawnWard` 17-60): no period gate, every tick; the map list for the dimension is created if missing; an equal entry is left alone, otherwise an entry at the same coords is removed and the new one added; syphons refresh once per run.
- Layout: 32 components (full list in rituals_b.json)

### AW029VeilOfEvil
- Name: Veil of Evil; crystal 1; cost 150000 / 20 LP
- Effect: Essence < refresh: nausea. Else registers this stone in AlchemicalWizardryEventHooks.forceSpawnMap for its dimension with range 32 / 32 (same pattern as the ward); syphons refresh cost each run. Consumer (read): the same `onLivingSpawnEvent` (lines 288-320) after the ward block, for every mob except `EntityCreeper`. Entry used if its stone is a running `TEMasterStone` whose current ritual is `AW029VeilOfEvil` and the spawn is inside the same box (range 32 / 32): result ALLOW (or any other value) returns unchanged; DEFAULT becomes ALLOW; DENY becomes DEFAULT. Stale entries are removed. The loop returns at the first matching entry (the list is not checked further). performEffect (`RitualEffectVeilOfEvil` 17-60): identical to the ward apart from the map (forceSpawnMap).
- Layout: 56 components (full list in rituals_b.json)

### AW030FullStomach
- Name: Requiem of the Satiated Stomach; crystal 1; cost 100000 / 100 LP
- Effect: Every 20 world ticks (`worldTime % 20 == 0`, `RitualEffectFullStomach#performEffect` 22-78): players within 16 horizontal and 16 vertical of the stone centre. Essence < refresh x player count: nausea. Else the inventory at (x, y+1, z) is used if it is an IInventory, else (x, y-1, z). Each player eats at most one ItemFood per run: the first stack with saturation x heal x 2 + current saturation <= 20 loses one item, and the saturation is set to that sum. The code sets only foodSaturationLevel, so the hunger bar is not raised (quirk, keep). Syphons refresh x items eaten.
- Layout: 28 components (full list in rituals_b.json)

### AW031Convocation
- Name: Convocation of the Damned; crystal 10 if isDemonRitualCreativeOnly else 2; cost 15000000 / 0 LP
- Effect: Essence < refresh: nausea. Else for each reagent in the reagents list (list not read) with stored amount < 16000 in the ritual tag, drains up to 50 per run (one reagent per run, lightning 1 in 10). When all reagents are full and checkCreatePortal (not read) passes: places blockDemonPortal at y+1, calls TEDemonPortal.start, sets stone inactive. Syphons refresh cost per run. Class `RitualEffectDemonPortal`. Reagents, in order (the `reagents` constant): aether, aquasalus, terrae, incendium, sanctus, tenebrae, magicales, potentia. `neededAmount = 16000`, `drainRate = 50`. Per run: the first reagent (in that order) below 16000 in the tag is topped up by `min(50, 16000 - amount)` if `canDrainReagent` allows it (1 in 10 chance of a random lightning at the stone), then the loop stops (one reagent per run). Tag stores the amount under `ReagentRegistry.getKeyForReagent`. Portal completes only when all eight are at 16000 and `checkCreatePortal` passes: the block at y+1 is `IBloodAltar` with `hasDemonBlood()`, and y+2 is air. Then `blockDemonPortal` is placed at (x, y+1, z), `TEDemonPortal.start()` is called, and the stone is set inactive. Refresh is syphoned each run. `checkJars` (used by `startRitual`, which returns false with chat `message.ritualdemonportal.missingjar` when a jar is missing): eight `TEBellJar` tiles at (4,5,4), (-4,5,4), (4,5,-4), (-4,5,-4), (0,5,6), (0,5,-6), (6,5,0), (-6,5,0) relative to the stone. The jars are not drained by performEffect (their contents are read only as a check; the tag holds the reagents). Startup gate: the ritual cannot start without all eight jars.
- Layout: 128 components (full list in rituals_b.json)

### AW032Symmetry
- Name: Symmetry of the Omega; crystal 2; cost 15000000 / 0 LP
- Effect: Every 200 world ticks: OmegaStructureHandler.getStructureStabilityFactor(5 radius, up) gives stability, enchantability, enchantmentLevel (structure rules not read). If stability > 0 and one reagent totals >= 32000 across the 4 jars (class `RitualEffectOmegaTest`, `performEffect` lines 37-126 read): the test runs only when `worldTime % 200 == 0` (full world time, not `% 24000`). Jars (`getJarLocation`, relative to the stone): (-3,0,0), (3,0,0), (0,0,-3), (0,0,3); each `IReagentHandler`'s contents (side UP) are summed per reagent, and the first reagent with total >= 32000 is chosen. `tickDuration = 18000 + (int)(18000.0 * Math.sqrt(stab / 700))` (`stab / 700` is integer division, then sqrt). Players in the box x+0.5, y+1.5, z+0.5 (range 0.5): for the first player whose `OmegaRegistry` paradigm for the reagent `convertPlayerArmour(...)` accepts: set their reagent amount and max to tickDuration, reagent type, additional max HP from the paradigm, send the reagent bar packet; then drain up to 32000 from the jars in order (lightning and block update on each drained jar), set the stone inactive, and stop. `drainTotal = 32000`, `isTesting = false`. Structure: `OmegaStructureHandler.getStructureStabilityFactor(world, x, y, z, 5, UP)` returns `stability`, `enchantability`, `enchantmentLevel` (its body is not read); `getStructureStabilityFactor` is called every run, not gated by essence (no nausea branch in this method). For a player on the stone (0.5 box at y+1.5) whose omega paradigm converts their armour: sets reagent amount, max, type and additional max HP, sends the reagent bar packet, drains 32000 from the jars with lightning, sets stone inactive.
- Layout: 116 components (full list in rituals_b.json)

### AW033Stalling
- Name: Duet of the Fused Souls; crystal 2; cost 15000000 / 5000 LP
- Effect: Every 20 world ticks (`worldTime % 20 == 0`, `RitualEffectOmegaStalling#performEffect` 22-51). Beacon at (x, y+5, z) must be a TileEntityBeacon with levels >= 4. For each player within 100 horizontal and 100 vertical: if the network can syphon refresh (silent skip otherwise, no nausea), gets the reagent's omega paradigm (skipped when none) and sets omega stalling 100; syphons (int) refresh x min(paradigm cost per tick, 1).
- Layout: 124 components (full list in rituals_b.json)

### AW034Crafting
- Name: Rhythm of the Beating Anvil; crystal 1; cost 15000 / 10 LP
- Effect: Runs every tick if potentia present, else every 4 ticks. Essence < refresh: nausea. Reads 3x3 grid items from inventories around the stone at slot slotDesignation (ritual tag) via getSlotPositionForDirection (not read); a failed craft sets didLastCraftFail and the next run advances the slot. Output side is chosen by stone direction 1 south, 2 west, 3 north, 4 east at 2 blocks off; other sides are inputs; virtus adds output to inputs. Requires the output to accept the whole stack. Class `RitualEffectCrafting` (lines 34-269 of the class; 180-269 read). Syphon loop (187-250, read): for each recipe slot n, search the input inventories (the list, plus the output inventory when virtus is present) for a matching stack (`areItemsEqualForCrafting`) by slot; a slot is used once per item-count; a stack is taken via `syphonMap`. If any recipe slot finds no item: `didLastCraftFail = true` and return. Otherwise `CraftingManager` result (3x3 `InventoryCrafting`) is inserted into the output (`SpellHelper.insertStackIntoInventory`, DOWN), then the syphon map is applied: container items (`hasContainerItem`) are replaced by their container, others lose one per use, cleared at 0. Virtus 2 drains when the output doubled as an input; refresh syphoned; potentia 2 drained if present. Block updates at (x, y-1, z+-2) and (x+-2, y-1, z). The grid position helper `getSlotPositionForDirection(slot, dir)`: `x = slot % 3 - 1`, `z = slot / 3 - 1`; dir 1 gives (x, 2, z), 2 gives (z, 2, -x), 3 gives (-x, 2, -z), 4 gives (-z, 2, x), other (0, 0, 0). `areItemsEqualForCrafting` and the wildcard test: not read (the same wildcard helper as AW020 is at `RitualEffectCrafting#areItemStacksEqualWithWildcard`, body not read).
- Layout: 26 components (full list in rituals_b.json)

### AW035PhantomHands
- Name: Orchestra of the Phantom Hands; crystal 1; cost 10000 / 0 LP
- Effect: Every 20 world ticks: up to 4 output-focus buffer chests (getOutputBufferChestLocation, not read) are scanned for OutputRoutingFocus items; each focus group defines a RoutingFocusParadigm. Input buffer chests (getInputBufferChestLocation, not read) feed InputRoutingFocus items; items matching the paradigm are moved to the output chest with maximumAmount limits. Class `RitualEffectItemRouting` (`performEffect` 30-168 read in full). Gate: `worldTime % 20 == 0`; no essence check and no syphon in performEffect (`getCostPerRefresh`, lines 201-203, not read). Output buffer chests (`getOutputBufferChestLocation`, relative to the stone): (2,0,2), (-2,0,2), (2,0,-2), (-2,0,-2); each `IInventory` found is a focus inventory. Per focus inventory: a `RoutingFocusParadigm` is built from consecutive `OutputRoutingFocus` stacks (position and facing, logic; the paradigm is cleared when a focus follows a non-focus stack). For each non-focus key stack, the output chest is the first `IInventory` at one of the focus locations. Input buffer chests (`getInputBufferChestLocation`: (1,0,0), (-1,0,0), (0,0,1), (0,0,-1)): each `InputRoutingFocus` stack in them names a source chest (`xCoord/yCoord/zCoord(stack)`) and a set direction; that source's slots are filtered by its `ISidedInventory` slot list and the take-side test, then each stack matching `parad.doesItemMatch(key, stack)` is inserted into the output chest (`SpellHelper.insertStackIntoInventory`, limited to `parad.maximumAmount` when > 0) and the remainder is written back. Notes: the leftover size variable (`size = newStack.count`) is written but unused; `newStack` is dereferenced at line 143 without a null test. Virtus, potentia, and other reagents: none in this method.
- Layout: 24 components (full list in rituals_b.json)

### AW036SphereIsland
- Name: Blood of the New Moon; crystal 2; cost 10000 / 0 LP
- Effect: Every tick (`RitualEffectSphereCreator#performEffect` 27-128; `worldTime % 1`). Essence < refresh: nausea. Needs an IInventory at (x, y+1, z) only (no fallback below) with size >= 1: slot 0 stack size is the radius (return if 0; capped at MAX_RADIUS 32); slot 1 stack size an extra vertical offset, raised to radius+3 if smaller. Walks the cells inside radius+0.5 from a cursor kept in the stone's custom tag (flag `hasWorked`, default (-r,-r,-r), `getLastPosition` 135-137). A solid block at yN (y-offset) with air or fluid at yP (y+offset) is swapped (BlockTeleposer.swapBlocks, flag 2) and syphons refresh; terrae 1 drained (canDrainReagent) turns the emptied yN cell into dirt. At most one swap per run: after a swap the next in-sphere cell stores the cursor and returns. When the walk ends the stone is set inactive and the cursor is stored at (r+1, -r, -r). A later run clamps that cursor to r, so with the same radius only the x = r slice is swept unless the custom tag is cleared on activation (not read: check the base class before the contract).
- Layout: 16 components (full list in rituals_b.json)

### Alpha Pact and Apiary Overclock
- RitualEffectAlphaPact and RitualEffectApiaryOverclock: both class files exist, but no other file in the decompiled tree names either class (`grep -rl`, file names only) and AlchemicalWizardry#initRituals does not register them. Unreachable in the original: no ticket; the contract notes them as unreachable.


### Gaia cooldown (AW017, rituals_a) and the ritual diviner
- Gaia: `RitualEffectBiomeChanger` overrides `getInitialCooldown()` to 200 ticks (244-246, the only override; no period override). `getCostPerRefresh()` = `AlchemicalWizardry.ritualCostGaia[1]` (239-241); the config default is {1000000, 0}, so [0] is the activation LP and [1] the refresh cost (default 0). Blacklist key "Ritual of Gaia's Transformation" (BloodMagicConfiguration 157, 393).
- ItemRitualDiviner (`common/items/ItemRitualDiviner.java` 33-41): constructor `setEnergyUsed(100)` and `maxMetaData = 4`; `getEnergyUsed` is not overridden in the diviner (base getter not read). Port: energy 100, max meta 4.

### spell_devices

# Blood Magic spell and alchemy devices (gap pass)

Gap pass over the devices of the spell and alchemy lanes that have tickets but no spec section. Java: `assets/decompiled/BloodMagic-1.7.10-1.3.3-17`. Numbers are from the methods named in each section. Items outside the list below are not read.

## Spell table (BlockHomHeart and TEHomHeart)

- Block `spell_table` (BlockHomHeart, a BlockContainer, registry `blockHomHeart`; tile entity TEHomHeart, registry `containerHomHeart`). Three icons: top, bottom, side. Which side uses which icon (func_149691_a, 42-51) not read.
- Activation (BlockHomHeart.func_149727_a, 53-74): ignored while the player is sneaking. Right-click while holding a BlankSpell (unbound_crystal) writes `xCoord`, `yCoord`, `zCoord` and `dimensionId` into that stack's NBT and returns true. Any other held item, or no item, returns false. No GUI opens.
- Binding is therefore the only way an unbound_crystal becomes bound: the crystal stores the heart's position and dimension and holds no spell itself. The spell comes from the altar next to the heart (below).
- Spell source (TEHomHeart.getSpell, 56-102): checks four horizontal neighbours at the heart's Y in this order: x-1, x+1, z-1, z+1. A neighbour counts only if it is a TEAltar, and only its slot 0 item is read. The first item that matches the spell registry wins. The heart holds no inventory and no spell of its own.
- Registry match (HomSpellRegistry.getSpellForItemStack, 15-34): walks the spell list in registration order. A block-item entry matches by block class and the same block; any other entry matches by item identity. First match wins.
- canCastSpell (12-14): always true.
- getCostForSpell (16-32): the spell's energy for the modified paradigm: 0 offensive ranged, 1 offensive melee, 2 defensive, 3 environmental. Returns 0 with no spell. getModifiedParadigm (104-124) reads the skull above the heart: skeleton 0, wither skeleton 1, zombie 2, creeper 3; a player head or no skull gives -1, which costs 0 and casts nothing.
- castSpell (34-54): runs the spell's right-click handler for the same paradigm and returns that spell's energy for it. Returns 0 with no spell. The heart itself draws no LP.
- LP path of a cast (BlankSpell.onItemRightClick, 50-70): if the player is sneaking or the owner check fails, nothing happens. If the heart is found and canCastSpell is true, the first syphon draws getCostForSpell from the soul network. Only if that syphon succeeds does the spell run: the second syphon draws the value castSpell returns, and its result is ignored. So a failed first syphon means the spell does not run. A failed second syphon cannot stop the spell, which has already run. The same paradigm value is drawn twice (cost, then castSpell's return). A fizz sound plays either way. The syphon itself (EnergyItems.syphonBatteries, 65-87) forwards to SoulNetworkHandler.syphonAndDamageFromNetwork on the server, which is not read.

### HomSpell trigger items (AlchemicalWizardry 1434-1442)

Each row is one `HomSpellRegistry.registerBasicSpell(new ItemStack(...), new Spell...())` call. Only ModItems.apprenticeBloodOrb is a mod item. The other eight triggers are vanilla items or blocks, named in the Note column.

| Trigger (Java) | Spell class | Note |
|---|---|---|
| Items.field_151033_d | SpellFireBurst | vanilla item `minecraft:flint_and_steel` |
| Blocks.field_150432_aD | SpellFrozenWater | vanilla block `minecraft:ice` |
| Blocks.field_150335_W | SpellExplosions | vanilla block `minecraft:tnt` |
| ModItems.apprenticeBloodOrb | SpellHolyBlast | mod item `apprentice_blood_orb`, in items |
| Items.field_151073_bk | SpellWindGust | vanilla item `minecraft:ghast_tear` |
| Items.field_151114_aO | SpellLightningBolt | vanilla item `minecraft:glowstone_dust` |
| Items.field_151131_as | SpellWateryGrave | vanilla item `minecraft:water_bucket` |
| Blocks.field_150343_Z | SpellEarthBender | vanilla block `minecraft:obsidian` |
| Items.field_151079_bi | SpellTeleport | vanilla item `minecraft:ender_pearl` |

- Lang names and sprites: not read. The vanilla triggers use the game's own sprites. The apprentice blood orb sprite is not read.
- Items missing from planning/mods/blood_rust.features.json: none of the mod's own trigger items. The eight vanilla triggers are not in items by design.

## Energy Blaster and Energy Bazooka

Both are EnergyItems. Ids: `energy_blaster` (EnergyBlast, registry `energyBlaster`, the unlocalised name is `energyBlast`) and `energy_bazooka` (EnergyBazooka).

- Activation (both): sneak right-click, or a right-click when the item is not owned by the player, toggles the active flag and stores `worldTimeDelay` = (world time - 1) mod 100 in the NBT. A plain right-click when inactive does nothing.
- Charge or cooldown: a delay counter. Blaster: 15 ticks after each shot. Bazooka: 150 ticks after each shot. Each tick (func_77663_a, 79-100 blaster, 93-114 bazooka) the delay counts down on the server.
- LP upkeep (both): every 100 world ticks, when the stored `worldTimeDelay` matches and the flag `isActive` is set and the player is not in creative, 50 LP is syphoned. If that fails, the item is set inactive. The per-shot cost is getEnergyUsed(), whose value is not read (defined in EnergyItems, not read).
- Shot (blaster, EnergyBlast.func_77659_a, 50-77): needs active, delay 0, and a successful syphon of getEnergyUsed() (creative skips it). On the server it spawns one EnergyBlastProjectile with the item's `damage` field (set in its constructor, lines 24-32, not read) and sets delay 15. Sound `random.bow`.
- Shot (bazooka, EnergyBazooka.func_77659_a, 50-91): same gates. Spawns one EntityEnergyBazookaMainProjectile with the item's `damage` field, sets delay 150, and pushes the player backwards: velocity = -(look vector) x 3.0 per axis, fall distance reset to 0. Sound `random.fizz`.
- Sprites: two fields, activeIcon and passiveIcon. Which one getIcon (41-48) returns is not read.
- The item's damage value is set to 0 every tick (func_77964_b(0)).
- Not read: the constructor values (damage, durability) and the tooltip (func_77624_a).

## Energy Bazooka projectile family

Base class EnergyBlastProjectile (extends Entity, see the spell projectile section for the shared body). Main bazooka: EntityEnergyBazookaMainProjectile. Secondary: EntityEnergyBazookaSecondaryProjectile.

- Main launch: the base constructor (shooter) sets speed 0.8 x 1.5 = 1.2 blocks per tick (plus a gaussian jitter of 0.0075), maxTicksInAir 600, projectileDamage = the damage argument. No gravity term in the base update.
- Main, block hit (onImpact(MOP), 49-62): explosion power 5.0, no env damage (flag false), then spawnSecondaryProjectiles, then it dies.
- Main, entity hit (onImpact(Entity), 65-79): the shooter takes 1.0 damage and it dies if the entity is the shooter after tick 3. Otherwise, if the entity is living, it spawns the secondaries. Then explosion power 5.0 and it dies.
- spawnSecondaryProjectiles (81-96): 20 secondaries at the main's position, each with damage 15. Each velocity axis is (rand - rand) x 0.5, so up to about ±0.5 per axis, not normalised. The shooter is copied to each.
- Secondary, damage: the damage field is set by its constructor to 15. An entity hit (onImpact(Entity), 335-346) deals `damage + d6()` (d6 at 348-350, not read), explosion power 2.0 with no env damage, and it dies. The shooter hit is as for the main (1.0 damage, dies after tick 3).
- Secondary, block hit (onImpact(MOP), 321-332): groundImpact(side) then explosion power 2.0 with no env damage at the hit. It does not die on the block hit.
- Secondary ricochet (ricochet, 392-451, private): flips the velocity axis of the hit face (sides 0/1 flip y, 2/3 flip z, 4/5 flip x) and adds 1 to ricochetCounter. When the counter passes getRicochetMax() (453-455, value not read), it is scheduled to die with 4 smoke particles per face.
- Secondary update (func_70071_h_, 124-238), life and gravity: not read.
- Secondary launch values (velocity set directly in the main; its own func_70186_c at 81-98): not read.

## Spell projectile bodies (fire, ice, explosion, holy, lightning, water, mud, teleport, wind)

All extend EnergyBlastProjectile (package common/entity/projectile). The shared body (func_70071_h_, 179-293):

- Speed 1.2 blocks per tick on launch, straight line, no gravity term. Life 600 ticks (maxTicksInAir), then it dies.
- Hit test each tick: a ray from the old to the new position against blocks (no collision flags), and entities whose box is grown by 0.3. The shooter counts only from tick 5 on. The nearest hit wins, measured to the grown box; a body behind the first block hit is not reached. A hit calls onImpact(MovingObjectPosition).
- A shooter hit after tick 3 (onImpact(Entity) in every subclass unless noted): hits on the shooter do nothing in play: no damage, and the projectile flies on.
- Base hit on a block: explosion power 0.1 at the hit, then it dies. Base hit on an entity: potion `field_76437_t` for 60 ticks at level 2 (vanilla potion, name not resolved), `doDamage(projectileDamage)`, explosion power 0.1, then it dies.

Per projectile (block hit, then entity hit):

- FireProjectile (block 51-72, entity 75-96): block hit sets each air cell in the 3x3x3 around the hit to fire (Blocks.field_150480_ab). Entity hit: sets the target on fire for 10 x projectileDamage seconds, sets the attacker, and if the target has no fire resistance and is not immune to fire, deals projectileDamage and clears its invulnerable time. Otherwise deals 1.0. Then a fire block at the hit position if that cell is air. Dies.
- IceProjectile (block 52-63, entity 66-85): block hit does nothing (empty branch). Entity hit: if the target is immune to fire (not: in water), 2 x damage and potion `field_76421_d` for 200 ticks at level 2. Else damage and the same potion for 100 ticks at level 1.
- WaterProjectile (block 46-57, entity 60-75): block hit does nothing. Entity hit: if immune to fire (not: in water), 2 x damage and Drowning (customPotionDrowning) for 80 ticks at level 1. Else damage and Drowning for 80 ticks at level 0. The shooter hit does no damage.
- WindGustProjectile (block 50-61, entity 64-75): block hit does nothing. Entity hit: the target's x and z velocity = projectile velocity x 0.25 x damage, its y velocity = 1.5.
- ExplosionProjectile (block 63-76, entity 79-89): block hit explosion power 2.0 with the flag `causesEnvDamage`. Entity hit: damage, then explosion power 2.0 with the same flag, then dies.
- HolyProjectile (block 50-61, entity 64-81): block hit does nothing. Entity hit: 2 x damage if the target is undead, else damage.
- LightningBoltProjectile (block 51-63, entity 66-84): flag `causeLightning`. Block hit with the flag spawns a lightning bolt at the hit. Entity hit with the flag spawns a bolt at the target. Without the flag, the entity takes damage.
- MudProjectile (block 66-77, entity 80-95): block hit does nothing. Entity hit: flag `doesBlindness` gives blindness (vanilla potion `field_76440_q`, not resolved) for 100 ticks at level 0. Without it, potion `field_76421_d` for 100 ticks at level 2. Then damage.
- TeleportProjectile (block 66-91, entity 94-119): flag `isEntityTeleport`. Block hit: when the flag is set, the shooter is an EntityPlayerMP in the same world, EnderTeleportEvent is not cancelled, the shooter dismounts and is moved to the event target (the hit point). Entity hit: with the flag, the same move of the shooter. Without it, SpellTeleport.teleportRandomly(target, 64.0).
- Not read: EntityBloodLightProjectile (a projectile in the same package, not in the spell list above). The constructor arguments the spells pass (damage, flags) are read in the spell classes, not here.

## Custom potion details (ids, colour, icon, bad flag)

The 17 custom potions are created in AlchemicalWizardry.java 1106-1123 as `new Potion...(id, isBad, colour).func_76399_b(0, 0).func_76390_b(name)`. Effects and logic are in alchemy.json (effects list). This section gives the registration values the effects table does not.

| id | Name | Class | Bad | Colour | Icon index | Default Potion ID |
|---|---|---|---|---|---|---|
| drowning | Drowning | PotionDrowning | true | 0 | (0,0) | 100 |
| boost | Boost | PotionBoost | false | 0 | (0,0) | 101 |
| projectile_protect | Whirlwind (unlocalised; the effect is Projectile Protection) | PotionProjectileProtect | false | 0 | (0,0) | 102 |
| inhibit | Inhibit | PotionInhibit | false | 0 | (0,0) | 103 |
| flight | Flight | PotionFlight | false | 0 | (0,0) | 104 |
| reciprocation | Reciprocation | PotionReciprocation | false | 16777215 (white) | (0,0) | 105 |
| flame_cloak | Flame Cloak | PotionFlameCloak | false | 0 | (0,0) | 106 |
| ice_cloak | Ice Cloak | PotionIceCloak | false | 0 | (0,0) | 107 |
| heavy_heart | Heavy Heart | PotionHeavyHeart | true | 0 | (0,0) | 108 |
| fire_fuse | Fire Fuse | PotionFireFuse | true | 0 | (0,0) | 109 |
| planar_binding | Planar Binding | PotionPlanarBinding | true | 0 | (0,0) | 110 |
| soul_fray | Soul Fray | PotionSoulFray | true | 0 | (0,0) | 111 |
| soul_harden | Soul Harden | PotionSoulHarden | false | 0 | (0,0) | 112 |
| deaf | Deafness | PotionDeaf | true | 0 | (0,0) | 113 |
| feather_fall | Feather Fall | PotionFeatherFall | false | 0 | (0,0) | 114 |
| demon_cloak | Demon Cloaking | PotionDemonCloak | false | 0 | (0,0) | 115 |
| amphibian | Amphibian | PotionAmphibian | false | 0 | (0,0) | 116 |

- Every class is a stub (constructor and func_76399_b only) except PotionSoulFray, which adds an override that clears curative items each tick (func_76394_a, 17-19) and returns true for every duration/level (func_76397_a, 21-23). Its effect is in alchemy.json.
- Ids are read from config with the defaults above (BloodMagicConfiguration 58-74). They are config values, so the port keeps them as named entries, not numbers.
- Deafness: the only use found is a client check (ClientEventHandler:31). Its action is not read.
- Demon Cloaking: the only references found are the declaration, registration and config id. No logic was found; the alchemy.json entry says the same.
- Amphibian: client water overlay check (ClientEventHandler:42) is in alchemy.json.

## Cores and plates

- Not read. The items Empty Core, Projectile Core, Self Core, Melee Core, Tool Core, Fire Core, Icy Core, Gusty Core, Earthen Core, Offensive, Defensive, Environmental, Power, Reduction and Potency Core, and the plates (Paradigm, Runic, Cracked Runic, Imbued Runic, Soul Runic, Unattuned Core, Input and Output Spell Cable), are not found as classes in common/items. Their behaviour, if any, is not read.

### spells

# Blood Magic 1.3.3-17 (1.7.10): spells slice

Source: assets/decompiled/BloodMagic-1.7.10-1.3.3-17, root WayofTime/alchemicalWizardry. Read: common/spell/simple (all 9 spells, ctors and 4 uses each), api/spell base classes (SpellEffect, SpellParadigm and its four subclasses' default cost and cast, SpellEffectRegistry, ComplexSpellEffect, ProjectileImpactEffect/SelfSpellEffect bases), common/spell/complex/effect/cse (getCostOfEffect of all 64 complex effects), common/tileEntity TESpell* chain methods (modifySpellParadigm, castSpell, the four applySpellChange, TESpellEnhancementBlock#getLimit and enhancementType, TESpellEffectBlock#getSpellEffect). Not read: every impact/effect body under complex/effect/impactEffects, the CSE modifyParadigm bodies, TESpellParadigmBlock#getSpellParadigm (paradigm per meta), TESpellModifierBlock#getSpellModifier, TESpellEnhancementBlock#getSpellEnhancement, the spell table (TEHomHeart) and the spell item registries, the spell crystal NBT (paradigm list, LP storage), SoulNetworkHandler.syphonAndDamageFromNetwork (LP side).

## Simple spells (common/spell/simple)

Held item keeps a paradigm index 0..3 (ranged, melee, defensive, environmental). Sneak + use cycles 0 to 1 to 2 to 3 to 0 and does nothing else. A normal use checks the owner, not sneaking, then syphons the energy of the item (creative players skip it) and runs the effect. Energies are `setEnergies(offensiveRanged, offensiveMelee, defensive, environmental)` in each constructor. Spell names are the class names; no lang key was found for them.

### Earth Bender (SpellEarthBender) 100 / 150 / 350 / 200
- Ranged: fires one MudProjectile (power 8).
- Melee: 9 MudProjectiles in a 3x3 fan (yaw step 10 degrees, pitch step 5 degrees).
- Defensive: places a 4x4 wall ring at distance 2 around the player and a 4x4 glass roof at +3 (only where air); 20 mobSpell particles.
- Environmental: within radius 3 horizontally and 1 vertically, water or flowing water becomes sand or dirt (random 50/50).

### Explosions (SpellExplosions) 400 / 500 / 1900 / 1500
- Ranged: ExplosionProjectile (power 6, flaming true).
- Melee: explosion 4 blocks in front, strength 3.0, flaming true.
- Defensive: explosion on the player, strength 4, not flaming.
- Environmental: 10 explosions (every 36 degrees) at radius 3 around the player, strength 2.0, flaming. The use returns null, not the item.

### Fire Burst (SpellFireBurst) 100 / 300 / 400 / 100
- Ranged: FireProjectile (power 7).
- Melee: 9 FireProjectiles fan (power 8, 2 as second argument).
- Defensive: every living entity in a box of 2 blocks around the player (not the player) is set on fire for 100 seconds and takes 2 damage.
- Environmental: each air block in the 3x3x3 around the player becomes fire with 80 percent chance.

### Frozen Water (SpellFrozenWater) 100 / 200 / 150 / 100
- Ranged: IceProjectile (power 6).
- Melee: 5 IceProjectiles in a fan (5 degree steps).
- Defensive: places a 5-wide layer of the block in Blocks field 150432 (named as ice from the spell; field not verified) in front of the player, the side picked by yaw; looking up or down (pitch beyond 40 or below -40) places it at the feet or the head.
- Environmental: still and flowing water becomes ice, from x-4 to x+2 and 3 blocks each way in y and z.

### Holy Blast (SpellHolyBlast) 100 / 300 / 500 / 400
- Ranged: HolyProjectile (power 8).
- Melee: damage 5 in a small box 2 blocks ahead (x3 against undead), explosion strength 1.0, not flaming; 5 particles.
- Defensive: 20 HolyProjectiles in a ring (every 18 degrees, power 8, 3).
- Environmental: all living entities within 3 blocks (not the player) take 5 damage (x3 undead), explosion strength 2.0 on the player.

### Lightning Bolt (SpellLightningBolt) 75 / 200 / 700 / 700
- Ranged: LightningBoltProjectile (power 8, not flagged). The owner check is inverted here (the use runs when checkAndSetItemOwner is false). Java quirk, verify in play.
- Melee: same inverted owner check; sets the world to rain and thunder (rain time 0).
- Defensive: 5 lightning bolts within 32 blocks horizontally and 8 vertically of the player.
- Environmental: LightningBoltProjectile (power 8, flagged true).

### Teleport (SpellTeleport) 500 / 300 / 500 / 1000
- Ranged: TeleportProjectile (power 8, true). Owner check inverted (as all four uses here).
- Melee: TeleportProjectile (power 8, false).
- Defensive: the player teleports randomly within 128 blocks.
- Environmental: every living entity within 3 blocks (not the player) teleports randomly within 128 blocks.

### Watery Grave (SpellWateryGrave) 250 / 350 / 500 / 750
- Ranged: WaterProjectile (power 8). Owner check inverted (all four uses).
- Melee: 9 WaterProjectiles fan (power 3, 3).
- Defensive: living entities within 3 blocks (not the player) take 2 damage (x2 if the flag from isInWater applies) and get Drowning for 100 ticks (level x-1).
- Environmental: a 5x5 layer of water at the player's feet level where air.

### Wind Gust (SpellWindGust) 300 / 400 / 300 / 500
- Ranged: WindGustProjectile (power 8).
- Melee: every living entity in a box 3 blocks ahead (not the player) gets velocity 2 horizontal along the look and 2 up.
- Defensive: the player gets velocity 5 along the look, fall distance reset to 0, plus a sound and 8 particles.
- Environmental: every living entity within 3 blocks (not the player) is pushed radially away at speed 2.

## Complex spells (common/spell/complex, api/spell)

### Chain (tile entities, common/tileEntity TESpell*)
- A Spell Paradigm block (the caster end) runs `castSpell`: it reads its paradigm, calls `modifySpellParadigm` (the chain), then `applyAllSpellEffects`, then `paradigm.castSpell(world, player, crystal)`.
- Each spell block applies its own change, then passes the paradigm to the block at its output direction (`getTileAtOutput`), and only if that block accepts input from that side (`canInputRecieveOutput`). The chain runs from the paradigm block outward, one block at a time.
- Effect block (Crucible of Fire, Ice Maker, Wind Generator, Earth Former; meta 0 fire, 1 ice, 2 wind, 3 earth): adds a new SpellEffect of its type to the buffered effect list (`addBufferedEffect`).
- Modifier block (default, offensive, defensive, environmental): sets the modifier of the last buffered effect.
- Enhancement block (meta 0 to 4 power, 5 to 9 cost, 10 to 14 potency; limits 1 to 5 by meta order): if the buffered list is empty, enhances the paradigm (melee has no paradigm enhancement, so it does nothing); otherwise adds one level to the last buffered effect, but only when that effect's current level is below the limit. Above the limit the block does nothing (`doBadStuff` is empty).
- A spell effect keeps type, modifier and the three enhancement counts (power, cost, potency). NBT tag: class name, type key, modifier key, and the three counts.

### Paradigms (api/spell; Particle Generator = projectile, Self Augmentator = self, Melee Aggregator = melee, Tool Forger = tool)
- Default cost with no effects: projectile 50, self 100, melee 0, tool 100.
- Total cost = (sum of each effect's cost) x sqrt(number of buffered effects), truncated to int. An effect with no registry entry for its paradigm, type and modifier costs 0.
- Projectile: cost, then one EntitySpellProjectile from the player with the buffered effects, returned via SoulNetworkHandler. Cost is taken from the network before the spawn.
- Self: applies the effects first (so enhancement changes count), then takes the cost, then runs each self effect.
- Melee: takes the cost, then runs entity effects and world effects (both lists), server side only for the world effects.
- Tool: server side only; takes the cost, prepares the tool from the crystal, puts it in held slot 0, and runs `onSummonTool`.

### Element x modifier x paradigm effects: cost formula (cse getCostOfEffect)
P = power enhancements, Q = potency enhancements, C = cost enhancements. Every formula is multiplied by 0.85^C unless shown otherwise. Impact class = the effect class in complex/effect/impactEffects/<element>/ (effect body not read). "none" = no class with that name exists in impactEffects; the cost class exists in cse.

Earth (impact classes exist for all but Tool Default and Tool Defensive):

| paradigm / modifier | cost (per effect) | impact class |
|---|---|---|
| melee / default | 50 (1.5Q+1)^3 (0.5P+1) | MeleeDefaultEarth |
| melee / defensive | 5 (1.2P+1) (Q^2/3 + 2 + 0.5Q) | MeleeDefensiveEarth |
| melee / environmental | 500 (2Q+1)^3 (0.25P+1) | MeleeEnvironmentalEarth |
| melee / offensive | 20 (1.5P+1)^3 (0.25P+1) | MeleeOffensiveEarth |
| projectile / default | 10 (P+3)^3 | ProjectileDefaultEarth |
| projectile / defensive | 3 (2P+1)^2 (2Q+1) | ProjectileDefensiveEarth |
| projectile / environmental | 20 (0.1(Q+1)) 3.47^Q | ProjectileEnvironmentalEarth |
| projectile / offensive | 10 (1.5Q+1) (P+1)^2 | ProjectileOffensiveEarth |
| self / default | 20 (1.5P+1)^2 (2Q+1) | SelfDefaultEarth |
| self / defensive | 750 (1.1P+1) (0.5Q+1) | SelfDefensiveEarth |
| self / environmental | 250 (1.2Q+1) (3P+2.5) | SelfEnvironmentalEarth |
| self / offensive | 10 (2P+1)^2 (Q+1) | SelfOffensiveEarth |
| tool / default | 1000 (1+0.1Q) (1+0.2P) | none (CSEToolDefaultEarth exists) |
| tool / defensive | 1000 (1+0.1Q) (1+0.2P) | none (CSEToolDefensiveEarth exists) |
| tool / environmental | 10 (1+0.8Q) (1.5P+3)^2 | ToolEnvironmentalEarth (DigAreaEffect) |
| tool / offensive | 1000 (no enhancement term) | ToolOffensiveEarth (ItemManipulator) |

Fire (impact classes exist for all but Tool Defensive):

| paradigm / modifier | cost | impact class |
|---|---|---|
| melee / default | 25 (1.2Q+1) (2.5P+2) | MeleeDefaultFire |
| melee / defensive | 30 (1.5Q+1) (3P+1) | MeleeDefensiveFire |
| melee / environmental | 25 (1.5P+1)^3 (0.25P+1) | MeleeEnvironmentalFire |
| melee / offensive | 500 (1+Q) (P+1) | MeleeOffensiveFire |
| projectile / default | 5 (1.5P+1)^2 (1.5Q+1) + 15Q | ProjectileDefaultFire |
| projectile / defensive | 25 (P+1)^2 (Q+1) | ProjectileDefensiveFire |
| projectile / environmental | 75 (0.5P+1) (0.5Q+1) | ProjectileEnvironmentalFire |
| projectile / offensive | 10 (1.3P+1)^2 (1.5Q+1) | ProjectileOffensiveFire |
| self / default | 10 x floor(10 x 1.5^(P+1.5Q)) | SelfDefaultFire |
| self / defensive | 25 (3Q+1) (2P+1) | SelfDefensiveFire |
| self / environmental | 15 x 1.7^P + 10 x Q^1.8 | SelfEnvironmentalFire |
| self / offensive | 300 (3P+1) (2Q+1) | SelfOffensiveFire |
| tool / default | 1000 (no enhancement term) | ToolDefaultFire (ItemManipulator) |
| tool / defensive | 500 (1+0.5P) (1+Q) | none (CSEToolDefensiveFire exists) |
| tool / environmental | 0 | ToolEnvironmentalFire (OnBreakBlockEffect) |
| tool / offensive | 1000 (1+0.3P) (1+0.2Q) | ToolOffensiveFire (LeftClickEffect) |

Ice (impact bodies: see the Ice section below):

| paradigm / modifier | cost |
|---|---|
| melee / default | 250 (Q+1) (1.5P+1) |
| melee / defensive | 50 (0.5Q+1) (0.7P+1) (0.5P+1) |
| melee / environmental | 20 (0.5Q+1) |
| melee / offensive | 40 (1.5Q+1) 1.5^P |
| projectile / default | 30 (Q+1) |
| projectile / defensive | 75 (2P+1) (Q+1) |
| projectile / environmental | 200 (2P+1) (2Q+1) |
| projectile / offensive | 60 (P+1) (3Q+1) |
| self / default | 20 (P+1) |
| self / defensive | 200 (3P+1) (2Q+1) |
| self / environmental | 10 (1.5Q+1) (3P+1) |
| self / offensive | 100 (2P+1) (2Q+1) |
| tool / default | 500 (1+0.3P) (1+0.1Q) |
| tool / defensive | 500 (1+0.2P) (1+0.5Q) |
| tool / environmental | 1000 (C only) |
| tool / offensive | 1000 (1+0.3P) (1+0.2Q) |

Wind (impact classes: no ProjectileDefensiveWind and no ToolDefaultWind in impactEffects/wind):

| paradigm / modifier | cost |
|---|---|
| melee / default | 350 (Q+1) (1.2P+1) |
| melee / defensive | 150 (Q+1) (0.7P+1) |
| melee / environmental | 100 (Q+1) (0.7P+1) |
| melee / offensive | 250 (Q+1) (0.7P+1) |
| projectile / default | 100 (Q+1) |
| projectile / defensive | 100 (Q+1), no cost enhancement term |
| projectile / environmental | 50 (P+1) (Q+1) |
| projectile / offensive | 100 (0.5Q+1) (P+1) |
| self / default | 100 (C only) |
| self / defensive | 500 (0.7P+1) (0.8Q+1) |
| self / environmental | 500 (0.7P+1) (0.2Q+1) |
| self / offensive | 100 (0.5P+1) |
| tool / default | 1000 (1+0.1Q) (1+0.2P) |
| tool / defensive | 150 (1+0.4P) (1+0.3Q) |
| tool / environmental | 150 (1+P) |
| tool / offensive | 0 |

Impact bodies: Earth and Fire (projectile, self, melee, tool), Ice (all 16) and Wind (14 of 16) are in the sections below. Missing impact classes: see "Cost classes without an impact body" below.

## Impact bodies: Earth and Fire, projectile and self (impactEffects/earth, fire)
Power P, potency Q (cost enhancements not used by impact bodies). Block-breaking loops skip air and fluids; "smash" is SpellHelper.smashBlock.
- ProjectileDefaultEarth: entity hit does nothing; tile hit removes every non-air, non-fluid, breakable block in a cube of radius int(0.5P+1) around the hit point.
- ProjectileDefensiveEarth: entity hit nothing; tile hit smashes blocks in a box of P horizontal and Q vertical, each with 60 percent chance.
- ProjectileEnvironmentalEarth (per tick): breaks blocks in a cube of P+1 horizontal and 0.5(P+1) vertical until the projectile has broken 2 x 3.47^Q; silk touch drops the block as an item.
- ProjectileOffensiveEarth: entity hit removes six natural terrain blocks (stone, gravel, dirt, grass and two others, not named here) in P horizontal and 3Q+1 deep under the target; tile hit nothing.
- SelfDefaultEarth: for each air column in P radius at feet-1, swaps it with the first solid block found going down up to 5+10Q blocks (raises the ground, teleposer swap).
- SelfDefensiveEarth: player gets health boost (field_76434_w) and customPotionHeavyHeart, duration 1200(P+1) ticks, amplifier 2Q+1.
- SelfEnvironmentalEarth: living entities within 2P+1.5 blocks get potion field_76437_t for 5P x 20 + 60 ticks at amplifier Q.
- SelfOffensiveEarth: smashes blocks in P horizontal and Q+1 deep under the player, each with 70 percent chance.
- ProjectileDefaultFire: entity hit places fire where the target stands if air (radius 0); tile hit places fire on the impact block if air (radius 0).
- ProjectileDefensiveFire: entity hit sets target on fire for 3(Q+1) seconds; tile hit smelts every non-air block in a P-radius box (SpellHelper.smeltBlockInWorld).
- ProjectileEnvironmentalFire (per tick): evaporates water in a cube of P+1 horizontal and 0.5(P+1) vertical.
- ProjectileOffensiveFire: entity hit replaces air in P horizontal and 3Q+1 deep under the target with lava (field 150356_k) at level 7, which soon dries up; tile hit nothing.
- SelfDefaultFire: player set on fire for int(10 x 1.5^(P+1.5Q)) seconds.
- SelfDefensiveFire: replaces air in P horizontal and 3Q+1 deep under the player with lava (field 150356_k) at level 7, as ProjectileOffensiveFire.
- SelfEnvironmentalFire: fire on air in a cube of radius P around the player; smelts non-air in radius Q-1.
- SelfOffensiveFire: player gets customPotionFlameCloak for 300(2P+1) ticks, amplifier Q.

## Table block meta (common/tileEntity TESpell*Block getters, meta read from the world)
- Paradigm block (TESpellParadigmBlock#getSpellParadigm): meta 0 projectile, 1 self, 2 melee, 3 tool; any other meta gives self.
- Modifier block (TESpellModifierBlock#getSpellModifier): meta 0 default, 1 offensive, 2 defensive, 3 environmental; any other meta gives default.
- Enhancement block (TESpellEnhancementBlock#getSpellEnhancement): meta 0 to 4 power, 5 to 9 cost, 10 to 14 potency; any other meta gives cost.
- Effect block (TESpellEffectBlock#getSpellEffect): meta 0 fire, 1 ice, 2 wind, 3 earth; any other meta gives fire. Each call returns a new SpellEffect of that type (the SpellEffect constructor, and its default modifier and counts, not read).

## Impact bodies: Ice (impactEffects/ice, all 16 read)
P = powerUpgrades, Q = potencyUpgrades; cost enhancements are not read by any Ice body. Block ice = Blocks field_150432_aD, snow = field_150433_aE (the full snow block), block field_150431_aC (the snow layer). Potion "slow" = Potion field_76421_d (id field_76415_H; vanilla name not verified). SpellHelper.freezeWaterBlock and the other SpellHelper calls are not read.
- ProjectileDefaultIce: entity hit nothing; tile hit places ice on the air block on the hit face (radius 0).
- ProjectileDefensiveIce: entity hit nothing; tile hit runs over a cube of horizontal radius P+1 and vertical radius Q around the hit point: freezes water, then places snow on each air block that has a non-air block below it.
- ProjectileEnvironmentalIce (per tick): freezes water in a box of horizontal radius P+1 and vertical radius Q+1 around the projectile's block.
- ProjectileOffensiveIce: entity hit on a living entity gives slow for 60(P+1) ticks, amplifier Q; tile hit nothing.
- MeleeDefaultIce: target's hurt-resistant time drops by Q+1 (floor 0) when above 0; returns true.
- MeleeDefensiveIce (world effect): from the player's compass look direction, at range Q+1 blocks ahead, places ice on air in a strip of width P each side (2P+1 across) and height P+2 starting at the player's block level.
- MeleeEnvironmentalIce: spawns P+1 snowballs about 3 blocks from the target with random velocities; returns true.
- MeleeOffensiveIce: sets target's upward velocity to 0.3P+0.9, places up to 2 ice blocks on air at the target's column (y and y+1), zeroes its fall distance; returns true.
- SelfDefaultIce: sets player's upward velocity to 0.4P+0.75 (horizontal kept), places ice on air at the player's feet and head block (2 blocks), zeroes fall distance.
- SelfDefensiveIce: player gets customPotionIceCloak (AlchemicalWizardry static field) for 300(2P+1) ticks, amplifier Q.
- SelfEnvironmentalIce: from the look direction, a strip starting at the player's block, length 5P+3 forward and width Q+1 each side (2Q+3 across), at feet-1 level, places ice on each air block.
- SelfOffensiveIce: up to P+1 living entities (not the player) within horizontal P+1 and vertical 0.5P+1 get slow for 60(1+P) ticks, amplifier Q.
- ToolDefaultIce (left click on entity): target gets slow for 200 ticks, amplifier P; returns 0.
- ToolDefensiveIce (summon): living entities (not the owner) within horizontal 2P+2 and vertical 3P+2 get slow for 200 ticks, amplifier 2Q; then over the same cube, freezes water and places block field_150431_aC on each air block above a solid top face.

## Impact bodies: Wind (impactEffects/wind, 14 of 16 read; ProjectileDefensiveWind and ToolDefaultWind absent)
P = powerUpgrades, Q = potencyUpgrades, C = costUpgrades (read only by ToolOffensiveWind). Potion "heavy heart" = AlchemicalWizardry customPotionHeavyHeart (static field). Potion effect durations in Java int arithmetic: `1 / (Q+1)` is integer division, so 100(2P+1)/(Q+1) is 100(2P+1) when Q = 0 and 0 when Q >= 1 (ProjectileOffensiveWind and ToolOffensiveWind). "Pull" and "push" are the sign of the velocity written.
- MeleeDefaultWind: living target: velocity -(0.5+0.7P) along the line to the player (pulls it in); non-living target returns false. Divides by sqrt of the distance as written (func_70032_d is already a distance).
- MeleeDefensiveWind: EntityLiving target gets upward velocity 0.5+0.5P; others return false.
- MeleeEnvironmentalWind (centred world effect at the hit point): item entities within radius 5Q+3 get pickup delay 0 and are collected by the player.
- MeleeOffensiveWind: living target pushed away from the player at speed 1+P, with +0.5 added to the vertical offset; non-living returns false.
- ProjectileDefaultWind: entity hit copies the projectile's horizontal x and z velocity to the target; tile hit nothing.
- ProjectileEnvironmentalWind (per tick): if the projectile's shooter is a player, item entities within horizontal P+1 and vertical Q+1 are collected by that player.
- ProjectileOffensiveWind: entity hit on a living target gives heavy heart, duration 100(2P+1)/(Q+1) (see int note), amplifier Q; tile hit nothing.
- SelfDefaultWind: extinguishes the player (Entity method func_70066_B, name not verified) and zeroes fall distance.
- SelfDefensiveWind: living non-player entities within radius 1.5P+1.5 get heavy heart for 200 ticks, amplifier Q.
- SelfEnvironmentalWind: living non-player entities within radius 1.5Q+1 of a point 0.7 below the player are pushed away from that point at speed 0.7+0.7P.
- SelfOffensiveWind: player's velocity set to the look vector times 1.5+0.4P; zeroes fall distance.
- ToolDefensiveWind (left click on entity): target's horizontal velocity += look (flattened, normalised) times 0.5(1+0.8P); vertical += that speed times (0.1+0.3Q); returns 0.
- ToolEnvironmentalWind (on block broken, server side only): item entities within 0.5 + P(P+1)/2 of the broken block's centre are collected by the player. Returns 0.
- ToolOffensiveWind (left click on entity): target gets heavy heart, duration 100(2P+1)/(Q+1) (see int note), amplifier Q; returns int 100(0.5Q+1)(P+1) x 0.85^C. The caller of that return value is not read.

## Impact bodies: Earth and Fire melee (impactEffects/earth, fire; part 1)
P = powerUpgrades, Q = potencyUpgrades. Melee bodies run on the centred hit point (onCenteredWorldEffect) or the target (entityEffect) or the look-direction strip (onWorldEffect). Block field_150480_ab (Fire defensive) name not verified.
- MeleeDefaultEarth (centred): every non-air block with no tile entity and breakable hardness in a cube of radius Q is turned into a falling block entity (EntityFallingBlock, same meta) at its position. The source block is not set to air in this body.
- MeleeDefensiveEarth (centred): from the player's look direction, a row of horizontal half-width Q+1 is swapped down column by column (BlockTeleposer.swapBlocks) for vertical depth int(2 + 0.5Q^2 + 0.5Q) blocks.
- MeleeEnvironmentalEarth (centred): in a cube of radius Q, each non-air block without a tile entity that has a dust form (SpellHelper.getDustForOre) drops that dust x3 as an item at the hit point, and the block is set to air.
- MeleeOffensiveEarth (centred): SpellHelper.smashBlock on every position in a cube of radius Q around the hit point.
- MeleeDefaultFire (entity): living target set on fire for 3P+3 seconds; non-living returns false.
- MeleeDefensiveFire (look strip): from the look direction, width Q+1 each side and length 5P+3 forward, starting one block ahead of the player's block, at heights feet-1 to feet+1 (3 layers), places block field_150480_ab on each air block.

## Impact bodies: Earth and Fire melee and tool (part 2; Earth tool digSurroundingArea and ToolOffensiveEarth#isMundaneBlock: see below)
- MeleeEnvironmentalFire (centred): SpellHelper.evaporateWaterBlock on every position in a cube of radius Q.
- MeleeOffensiveFire (entity): living target gets customPotionFireFuse (AlchemicalWizardry static field) for 20(7-P) ticks, amplifier Q; non-living returns false.
- ToolOffensiveFire (left click on entity): target set on fire for 3+4P seconds; returns int 10(1+P) x 0.85^C (the caller of that value not read).
- ToolDefaultFire (drops filter): each dropped item is replaced by its furnace-smelted result when one exists (FurnaceRecipes), else kept.
- ToolEnvironmentalFire (on block broken): in a cube of radius P around the broken block (offset one step back from the broken side), each block that is one of Blocks field_150351_n, field_150348_b, field_150347_e (vanilla names not verified) is replaced by block field_150353_l (name not verified) with chance 0.35+0.15Q; each one returns cost int 250(1-0.1P) x 0.85^C added to the return value, which is returned.
- ToolOffensiveEarth (drops filter): keeps only ItemBlock drops whose block is not in the static list mundaneList (Blocks field_150348_b, field_150347_e, field_150354_m, field_150351_n, field_150424_aL, field_150346_d; vanilla names not verified); other drops are removed.
- ToolEnvironmentalEarth (dig area, DigAreaEffect.digSurroundingArea): on a block hit, if the hit is not a block the method returns 0. Otherwise it breaks (breakBlock, DigAreaEffect method not read) every block in a box of horizontal half-width P on the two axes across the hit face and depth 2Q (2Q+1 layers including the hit layer) going into the block from the hit face (UP/DOWN faces extend down/up respectively; the four side faces extend along their axis). Returns 0.

## Cost classes without an impact body; CSE modifyParadigm (cse/*)
- Missing impact classes (checked against every class name in the decompile; none exists): ToolDefaultEarth, ToolDefensiveEarth, ToolDefensiveFire, ProjectileDefensiveWind, ToolDefaultWind. Only their CSE classes exist (cse/earth, cse/fire, cse/wind).
- What the game does then: the CSE's modifyParadigm runs on every cast whose paradigm matches, and it never adds an impact class. Nothing calls an impact body for these five, so the element of that effect is only its paradigm change, and its cost is still charged (getCostOfEffect of the CSE).
  - CSEToolDefaultEarth, CSEToolDefensiveEarth, CSEToolDefaultWind (tool paradigm only): set dig speed for one tool class (pickaxe, shovel, axe) from power enhancement (7, 9, 12, 16, 21, 27 for levels 0 to 5) and harvest level potency+2. So tool default and defensive Earth change digging, not a hit.
  - CSEToolDefensiveFire (tool paradigm only): crit chance +potency for "defFire", duration 1200 x power, tool string "Unbreaking" (power+1 numeral). No hit effect.
  - CSEProjectileDefensiveWind (projectile paradigm only): sets isSilkTouch on the projectile. So a Wind projectile defensive cast only makes block drops silk-touch; no impact body runs.
- CSE modifyParadigm in general: each CSE checks `instanceof` its paradigm and does nothing else for others. Projectile CSEs add an impact class with addImpactEffect(new <Impact>(power, potency, cost)), e.g. CSEProjectileDefaultEarth adds ProjectileDefaultEarth. Tool CSEs set tool dig speed, harvest level, crit, duration or tool strings on the SpellParadigmTool. Melee and self CSE bodies not read (the melee and self paradigm side is not read).

## Open questions
- Melee and self CSE modifyParadigm bodies not read; only the projectile and tool CSEs listed above.
- SoulNetworkHandler.syphonAndDamageFromNetwork (LP) not read: whether a failed syphon still runs the spell.
- Simple spell "energy" is the item's own store (EnergyItems); its capacity and the item registry are not read.
- Vanilla block and potion names behind SRG fields (field_150432_aD ice, field_76421_d slow, etc.) are not verified; the Java only gives the field names.
- Wind tool offensive returns a cost value (100(0.5Q+1)(P+1) x 0.85^C) that the table above gives as cost 0; the caller of that return is not read, so which one is charged is open.
<!-- parts:end -->
