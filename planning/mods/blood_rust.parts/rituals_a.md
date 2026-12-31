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
