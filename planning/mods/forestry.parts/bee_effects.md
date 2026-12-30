# Forestry slice: bee_effects (NEW = forestry_1.7.10-4.2.16.64)

Java: `forestry\apiculture\genetics\alleles\` (AlleleEffect, AlleleEffectThrottled, 17 effect classes, AlleleEffectNone).
Species that carry each effect: the species table in map_bees.md (column "effect"); not repeated here.

## Slice notes
- Ported as RF-free, block-and-entity rules. Each effect is an allele of the EFFECT chromosome; the housing calls
  `doEffect` once per tick and `doFX` for particles. No effect has a block entity or GUI of its own.
- Armour: `BeeManager.armorApiaristHelper.wearsItems(entity, uid, true)` returns the number of apiarist armour pieces
  (0 to 4) the entity wears. Every rule below that reads armour uses that count. Horizon needs the armour hook (see
  map_bees.md, "Apiarist armour"). Where the count is 4 or more, the effect does nothing to that entity.
- Miasmic exists in NEW (`AlleleEffect.createAlleles`, a Potion effect). map_bees.md says it is OLD-only: that note is wrong
  (follow-up for the map_bees owner). The 1.4.7 class is a different rule (last section).

### bee_effects: throttle, area and armour
Base class `AlleleEffect`, throttled subclass `AlleleEffectThrottled` (51 lines).
- Constructor args: (name, isDominant, throttle, requiresWorking, isCombinable). Dominant and combinable come from these.
- `validateStorage`: the throttled base wants an `EffectData(1, 0)` (one int, the counter). Creeper uses 3 ints,
  Fungification 2 ints; their own `validateStorage` overrides.
- `doEffect` (final in the throttled base), in order:
  1. If `requiresWorking` and `housing.getErrorLogic().hasErrors()`: return the storage. The counter does NOT advance.
  2. Counter `time = storage[0]`, then `time += 1` and stored. If `time < throttle`: return.
  3. Otherwise counter set to 0 and `doEffectThrottled` runs. Net: the effect runs on every `throttle`-th call that
     is not blocked by errors.
- Area `getModifiedArea(genome, housing)`: `territoryModifier = housingModifier.getTerritoryModifier(genome, 1.0F)`,
  area = genome territory * modifier, each axis raised to at least 1.
- Bounding box `getBounding`: same modified area, min = housing coordinates + (-0.5 * area), max = min + area.
  `getEntitiesInRange` returns the entities of the class whose box overlaps that box.
- Random point `Vect.getRandomPositionInArea(rand, area)`: a random point in [0, area) per axis.
- Glacial and Radioactive's block scan do NOT use the modified area: see their sections (raw territory).

### bee_effects: hurts
Entities hit or set alight. Armour counts are the apiarist pieces worn.

#### aggressive (AlleleEffectAggressive)
- Throttle 40, not requires working, not combinable, dominant.
- Every EntityLivingBase in the modified area: damage = 4 - armour count; if > 0, attackEntityFrom(damage type
  "bee.aggressive", damage). Table: 0 pieces 4, 1: 3, 2: 2, 3: 1, 4: none.

#### heroic (AlleleEffectHeroic)
- Throttle 40, requires working, not combinable, not dominant.
- Every EntityMob in the modified area takes 2.0 damage, type "bee.heroic". No armour.

#### misanthrope (AlleleEffectMisanthrope)
- Throttle 20, not requires working, not combinable, dominant.
- Every EntityPlayer in the modified area: damage = 4 - armour count, if > 0, type "bee.end". Same table as aggressive.

#### ignition (AlleleEffectIgnition)
- Throttle 20, not requires working, combinable, not dominant.
- Every EntityLivingBase in the modified area: chance (out of 1000) and fire seconds from the armour count:
  0 pieces: 50 (5%), 500 s; 1: 35 (3.5%), 350 s; 2: 20 (2%), 200 s; 3: 5 (0.5%), 50 s; 4 or more: no roll.
  A roll `nextInt(1000) < chance` sets fire with `setFire(seconds)` (MC: cannot lower an existing fire).
- Particles (own `doFX`): one call in two draws the base swarm particle; the other draws an ignition particle at the
  FX coordinates with y + 0.5.

#### creeper (AlleleEffectCreeper)
- Throttle 20, not requires working, combinable, dominant. Storage 3 ints: [0] throttle counter, [1] fuse ticks,
  [2] explosion force. `validateStorage` gives `EffectData(3, 0)` when the stored data is not 3 ints.
- Each throttled run:
  1. If fuse [1] > 0: fuse = fuse - 1; if fuse <= 0, `createExplosion(null, housing x, y, z, force [2], false)`. The
     fuse is set to 2 when triggered, so the blast is on the second throttled run after the trigger. Return.
  2. Else for each EntityPlayer in the modified area, in order: force [2] = 12 (set first, every player);
     count = armour pieces; if count <= 3: chance = 50 for 0, 35 for 1, 20 for 2, 5 for 3 (out of 1000), and force is
     set to 12, 10, 8, 6 for 0, 1, 2, 3 pieces. Roll `nextInt(1000) < chance`: play "mob.creeper" (volume 4.0) at the
     housing block and set the fuse to 2.
  Quirk: force is overwritten by each player in the loop, so the last player decides the force even if an earlier one
  triggered. 4 or more pieces: no roll and force 12 (set anyway).
- Explosion centre is the housing block coordinates (not + 0.5).

### bee_effects: helps
Potion effects on living entities (beatific, drunkard, miasmic) and mob control (repulsion).

#### beatific (AlleleEffectPotion, Potion.regeneration)
- Potion regeneration, duration 100 ticks, amplifier 0; throttle 200, chance 1.0 (every entity), requires working,
  not combinable, not dominant.
- Every EntityLivingBase in the modified area that is not an IMob gets it (good potion: no armour). Mobs are skipped.
- Particles: one call in two the swarm base; the other a potion-coloured effect particle (colour from the potion) at the
  FX coordinates, y + 0.5.

#### drunkard (AlleleEffectPotion, Potion.confusion)
- Confusion, duration 100, throttle 200, chance 1.0, requires working, not combinable, not dominant. A bad potion.
- Every EntityLivingBase in the modified area: armour count 4 or more: skipped; 3: 25 ticks; 2: 50; 1: 75; 0: 100.

#### miasmic (AlleleEffectPotion, Potion.poison) (NEW)
- Poison, duration 600, throttle 100, chance 0.1 (per entity, rolled `nextFloat() < 0.1` before anything else), requires
  working, not combinable, not dominant. A bad potion.
- Each EntityLivingBase in the modified area, rolled first, then armour: 4 or more: skipped; 3: 150 ticks; 2: 300;
  1: 450; 0: 600.

#### repulsion (AlleleEffectRepulsion)
- Throttle 100, requires working, combinable, not dominant.
- Every EntityMob in the modified area that has no `AIAvoidPlayers` task gets one at task priority 3:
  `AIAvoidPlayers(mob, 6.0, 0.25, 0.3)`. Never removed. No armour.

### bee_effects: changes blocks
Blocks in the housing's area change. Glacial and radioactive scan a box that is not the modified one.

#### glacial (AlleleEffectGlacial)
- Throttle 200, requires working, not combinable, not dominant.
- Housing temperature HELLISH, HOT or WARM: nothing. Any other temperature: 10 times, a random point in the RAW genome
  territory (no housing modifier, no minimum), at the housing origin with offset -0.5 * territory. If that block is
  `water` (Blocks.water, field_150355_j) and the block above is air, set it to `ice` (field_150432_aD).

#### snowing (AlleleEffectSnowing)
- Throttle 20, requires working, combinable, not dominant.
- Same temperature test as glacial (HELLISH, HOT, WARM: nothing).
- Once: a random point in the modified area (offset -0.5 * area). If the block below it is solid on top: if the block there
  is `snow_layer` with meta < 7, meta + 1 (flags 3); else if it is replaceable, place `snow_layer` meta 0 (flags 3).
- Particles (own `doFX`): one call in three a snow particle at a random point in the modified area (no temperature test),
  else the base swarm particle.

#### radioactive (AlleleEffectRadioactive)
- Throttle 40, not requires working, combinable, dominant. Two steps, both in the throttled run:
  1. harm: every EntityLivingBase in the modified area: damage = 8 - 2 * armour count; if > 0, attackEntityFrom(type
     "bee.radioactive"). Table: 0 pieces 8, 1: 6, 2: 4, 3: 2, 4: none.
  2. destroy: area = RAW genome territory * 2 (no housing modifier, no minimum); offset -0.5 * area around the housing.
     Up to 20 random points. Skip a point if y <= 1, y >= world height (256), the point is in the housing's column at or
     below the housing's y, or the block is air. Skip if the block is BlockAlveary, or its tile is an IBeeHousing, or its
     hardness is below 0 (unbreakable). Otherwise set air and STOP: at most one block per run.

#### fertile (AlleleEffectFertile)
- Throttle 6, requires working, not combinable, not dominant. Columns: x and z = housing centre + random in the modified
  area (`centre + nextInt(area) - area / 2`); y runs from housing y - area.y / 2 - 1 (min) to y + area.y / 2 + 1 (max).
- Up to 5 tries: scan the column top to bottom; the first block that ticks randomly and is IGrowable or IPlantable gets
  `scheduleBlockUpdate(x, y, z, block, 5)` (a block tick 5 ticks later, not growth now). A try with no such block re-rolls x and z.

### bee_effects: makes things
Items become mobs (reanimation, resurrection), experience (exploration), mushroom and cow changes (mycophilic).

#### reanimation (AlleleEffectResurrection, list "reanimation")
- Throttle 40, requires working, combinable, dominant. Reads EntityItems in the modified area; the list is shuffled each
  run (in place), then the first entity whose item matches an entry wins (one spawn per run). Entries:
  bone -> Skeleton, arrow -> Skeleton, rotten_flesh -> Zombie, blaze_rod -> Blaze.
- Match is `ItemStackUtil.isIdenticalItem`. Spawn at the item's position; stack size - 1; if 0 left, the item is set dead.
  An item already dead is skipped.

#### resurrection (AlleleEffectResurrection, list "resurrection")
- Throttle 40, requires working, combinable, dominant. Same procedure as reanimation with entries:
  gunpowder -> Creeper; ender_pearl -> Enderman; string -> Spider; spider_eye -> Spider; string -> CaveSpider;
  spider_eye -> CaveSpider; ghast_tear -> Ghast; dragon_egg -> EnderDragon (the dragon_egg block item).

#### mycophilic (AlleleEffectFungification)
- Throttle 10, not requires working, not combinable, dominant. Storage 2 ints: [1] cow counter.
- Each run, block part: a random point in the modified area, up to 10 tries: grass -> mycelium (setBlock); dirt that can
  see the sky -> mycelium; red or brown mushroom -> the mushroom block is removed and a giant mushroom grows there
  (WorldGenBigMushroom type 0 for brown, 1 for red). A try with none re-rolls the point.
- Cow part: the counter is 0..5 incremented each run; at 6 (every seventh run) reset to 0 and every EntityCow in the modified
  area becomes an EntityMooshroom at the same position, rotation and health (unless already a mooshroom), with a
  "largeexplode" particle.

#### exploration (AlleleEffectExploration)
- Throttle 80, requires working, not combinable, not dominant.
- Every EntityPlayer in the modified area: `addExperience(2)`. No armour.

### bee_effects: particles
- Base `doFX` (AlleleEffect): the FX point is `housing.getBeeFXCoordinates()`, or if that throws, the housing block centre
  (x + 0.5, y + 0.5, z + 0.5). Draws "particles/swarm_bee" with the genome's primary species icon colour (index 0).
  Every effect uses it unless it overrides `doFX`.
- Overrides: snowing (1 in 3 snow, else swarm); ignition (1 in 2 swarm, else ignition at y + 0.5); potion effects
  (beatific, drunkard, miasmic: 1 in 2 swarm, else potion-coloured particle at y + 0.5).
- Misanthrope, aggressive, heroic, creeper, radioactive, glacial, fertile, mycophilic, exploration, reanimation,
  resurrection, repulsion: base swarm particle only.

### bee_effects: none and festive easter
- `none` (AlleleEffectNone, dominant): no effect; base particle only.
- `festiveEaster` (AlleleEffectNone, dominant): no effect; base particle only. Placeholder in the Java; no behaviour.

### bee_effects: 1.4.7 miasmic (OLD only, not in NEW's effect list)
Class `forestry\apiculture\genetics\AlleleEffectMiasmic` (OLD, 90 lines). Constructor throttle 50, not combinable.
- Overrides `doEffect` (not the throttled base). Every 50th run (isThrottled), a box `getBounding(genome, housing, 1.0F)`.
  Each EntityPlayer in the box: roll `nextInt(1000) < 50` (5%); armour count 4 or more: skipped; 3: 200 ticks; 2: 400;
  1: 600; 0: 800. Potion: the obfuscated 1.4.7 Potion constant `ll.u.H`, which is poison in 1.4.7 (not confirmed in OLD).
- Particles: one call in two "swarm_bee" with the primary colour, else "poison.png" white (16777215), area as size.
- Version tag on the feature: "1.4.7" only if NEW never gained it; NEW has effectMiasmic (Potion), so the feature is shared
  and this class is a 1.4.7-only variant of it. Reported.

## Species (from map_bees.md, do not repeat the table)
aggressive: sinister, fiendish. heroic: heroic. ignition: demonic. creeper: austere. exploration: edenic.
reanimation: spectral. resurrection: phantasmal. snowing: merry. drunkard: tipsy. fertile: agrarian. mycophilic: boggy.
repulsion: hermitic. beatific: imperial. festiveEaster: leporine. No species in map_bees carries misanthrope, glacial,
radioactive or miasmic (open question for the map_bees owner).
