# bee_genetics: the shared genome model and the bee rules

Source: NEW = forestry_1.7.10-4.2.16.64 only. Read: core/genetics (Chromosome, Genome, Individual,
IndividualLiving, BreedingTracker, SpeciesRoot.getCombinations, mutations/ Mutation and its conditions);
apiculture/genetics (Bee, BeeGenome, BeeHelper, BeeFactory, BeeMutation, BeeMutationFactory, BeekeepingMode,
Jubilance* (4), BeeVariation, ApiaristTracker by outline); api EnumBeeChromosome, IBeeGenome, IClimateHelper.
Not read (other slices or rendering): BeeBranchDefinition, BranchBees, HiveDrop, DefaultBeeIcon*, the
ClimateHelper implementation (no class with that name under forestry/), MutationConditionRequiresResourceOreDict
getChance (lines 30-52), Genome#checkChromosomes, Config values (research boost multiplier, cap, clearInvalidChromosomes).
The 44 species and 58 mutations are in map_bees.md (## Bee species, ## Bee mutations): not repeated here.

Keys: the genome model is generic: trees and butterflies reuse Chromosome, Genome, Individual and
Mutation with their own karyotype (IChromosomeType) and alleles. Only the bee karyotype is written here.

### bee_genetics: Allele values and dominance

Alleles are the values a chromosome holds. Each allele has a dominant flag. The numbers are from
EnumAllele (NEW). Enum constants in declaration order; "dom" = dominant, "rec" = recessive.

- Speed (float, `Speed`): SLOWEST 0.3 dom, SLOWER 0.6 dom, SLOW 0.8 dom, NORMAL 1.0 rec, FAST 1.2 dom,
  FASTER 1.4 rec, FASTEST 1.7 rec.
- Lifespan (int, `Lifespan`): SHORTEST 10 rec, SHORTER 20 dom, SHORT 30 dom, SHORTENED 35 dom, NORMAL 40 rec,
  ELONGATED 45 dom, LONG 50 rec, LONGER 60 rec, LONGEST 70 rec.
- Fertility (int, `Fertility`): LOW 1 dom, NORMAL 2 dom, HIGH 3 rec, MAXIMUM 4 rec.
- Flowering (int, `Flowering`): SLOWEST 5 dom, SLOWER 10 rec, SLOW 15 rec, AVERAGE 20 rec, FAST 25 rec,
  FASTER 30 rec, FASTEST 35 rec, MAXIMUM 99 dom.
- Territory (area, `Territory`, x y z): AVERAGE 9,6,9 rec, LARGE 11,8,11 rec, LARGER 13,12,13 rec,
  LARGEST 15,13,15 rec. No territory allele is dominant.
- Tolerance (`Tolerance`, maps to EnumTolerance by the same ordinal): NONE rec, BOTH_1 dom, BOTH_2..BOTH_5 rec,
  UP_1 dom, UP_2..UP_5 rec, DOWN_1 dom, DOWN_2..DOWN_5 rec. Names read as: BOTH_n tolerates n steps either
  way, UP_n n steps up, DOWN_n n steps down (inferred from the names; the ClimateHelper that uses them was not read).
- Other bee alleles (bool, species, flower provider, effect) are declared per species or per template; their
  dominance is in the species data (map_bees), not here.

The Java allele classes: AlleleFloat, AlleleInteger, AlleleBoolean, AlleleArea, AlleleTolerance,
AlleleFlowers, AlleleSpecies (binomial, authority, branch, climate, humidity, hasEffect, isSecret,
isCounted); AlleleFactory creates them; AlleleRegistry holds them by UID and by chromosome type.

### bee_genetics: Bee chromosome slots

EnumBeeChromosome (api/apiculture), ordinal = slot index in the genome array:

0 SPECIES (IAlleleBeeSpecies) - the karyotype key; template lookup uses this slot's active species
1 SPEED (float) - BeeGenome.getSpeed
2 LIFESPAN (int) - getLifespan; also the bee's starting health
3 FERTILITY (int) - getFertility
4 TEMPERATURE_TOLERANCE (tolerance) - getToleranceTemp
5 NOCTURNAL (bool) - getNocturnal
6 HUMIDITY (deprecated, kept so the slot indices do not move)
7 HUMIDITY_TOLERANCE (tolerance) - getToleranceHumid (BeeGenome 98-100, body not read; by name)
8 TOLERANT_FLYER (bool) - getTolerantFlyer
9 CAVE_DWELLING (bool) - getCaveDwelling
10 FLOWER_PROVIDER (flowers) - getFlowerProvider
11 FLOWERING (int) - getFlowering
12 TERRITORY (area) - getTerritory (x, y, z)
13 EFFECT (bee effect) - getEffect

BeeGenome reads every getter as the active allele of its slot. A slot with a null chromosome throws in
the getter only if it has no template; the NBT loader fills missing slots from the species template.

### bee_genetics: Chromosome and inheritance

A Chromosome holds two alleles: primary and secondary (stored UID0 and UID1).

Active and inactive (Chromosome.getActiveAllele, getInactiveAllele), with P = primary, S = secondary:
- active: if P is dominant, P. Else if S is dominant, S. Else P.
- inactive: if S is not dominant, S. Else if P is not dominant, P. Else S.
So the active allele is the dominant one of the pair (primary wins a tie); the inactive is always the other.
Table: (P dom, S dom) active P inactive S; (P dom, S rec) P / S; (P rec, S dom) S / P; (P rec, S rec) P / S.

Inheritance (Chromosome.inheritChromosome(rand, parent1, parent2)), one slot, in this RNG order:
1. choice1 = parent1 primary if rand.nextBoolean() else parent1 secondary.
2. choice2 = parent2 primary if rand.nextBoolean() else parent2 secondary.
3. the child is (choice1, choice2) if rand.nextBoolean() else (choice2, choice1).
So the child's primary and secondary are random; dominance then decides what shows.

Random pick without inheritance: getRandomAllele = primary if nextBoolean else secondary.

Offspring slots are only made where both parents have a chromosome; otherwise the slot stays null.

### bee_genetics: Genome and NBT layout

Genome: an array of chromosomes, one per slot, of the karyotype length (14 for bees).

NBT (Genome.writeToNBT): compound key "Chromosomes" = list of compounds. Each entry has byte "Slot" (the
slot index, only non-null slots written) plus the chromosome's "UID0" (primary) and "UID1" (secondary)
strings in the same compound.

Reading (Genome.getChromosomes NBT loader, private static): the list is read by "Slot"; slots outside the
array are ignored; with Config.clearInvalidChromosomes an invalid allele is replaced by the template allele
and rewritten; a chromosome with an invalid allele for its slot's class throws. Then the species slot
(karyotype key) active species is looked up; every null slot gets a new Chromosome(template allele) from
speciesRoot.getTemplate(species UID).

Genome.isGeneticEqual: same slot count; for each slot both null or both present with equal primary UIDs and
equal secondary UIDs. Active/inactive order is not compared.

Genome.getActiveAllele(type) = chromosomes[type.ordinal()].getActiveAllele(). getChromosomes() returns a copy.

### bee_genetics: Individual and ageing

Individual: isAnalyzed flag (false at start). analyze() sets it and returns true only the first time.
NBT: read "IsAnalyzed" (boolean). Identity: getIdent/getDisplayName come from the species (other slice).
isPureBred(type) and isGeneticEqual(other) delegate to the genome.

IndividualLiving extends Individual: int health and maxHealth. NBT write: "Health", "MaxH", and
"Genome" (compound with the genome list) and "Mate" (compound) when present. Read the same keys.
A bee is alive while health > 0.

Starting health: the Bee constructor passes genome.getLifespan() to IndividualLiving(int). So a NORMAL
lifespan bee (40) starts at 40.

Ageing (IndividualLiving.age(world, lifespanModifier)):
- if lifespanModifier < 0.001: health = 0 (instant death).
- else ageModifier = 1 / lifespanModifier. While ageModifier > 1: decrease health by 1, ageModifier -= 1.
  Then with probability (remaining ageModifier) (world random nextFloat < ageModifier) decrease by 1 once more.
- decreaseHealth never goes below 0.
So each call removes 1/modifier health on average. Higher modifier = slower ageing (longer life).

Bee.age(world, housingLifespanModifier): finalModifier = housingLifespanModifier times the mode's
bee modifier lifespan (BeekeepingMode lifespan value, see Beekeeping modes), then IndividualLiving.age.
The genome's lifespan gene only sets the starting health; the modifiers set the rate.

### bee_genetics: Breeding tracker

BreedingTracker is a world-saved data (per player and per species root, via getBreedingTracker):
- Sets: discoveredSpecies (strings), discoveredMutations, researchedMutations.
- NBT keys: "SpeciesCount", "MutationsCount", "ResearchedCount" (ints) with lists "SD" (species),
  "MD" (mutations), "RD" (researched); mode name key "BMS". Values are written with writeValuesToNBT
  (count then the list). Mutation strings use MUTATION_FORMAT "%s-%s=%s"; the argument order of
  getMutationString was not read.
- registerMutation(mutation) adds to discoveredMutations; registerSpecies adds to discoveredSpecies;
  researchMutation adds to researched; isResearched/isDiscovered query them. registerBirth(individual) counts births.
- Player-owned mode name stored as "BMS".

ApiaristTracker (bees, outline only): adds counts queensTotal, dronesTotal, princessesTotal with
registerQueen, registerDrone, registerPrincess (and registerPickup that routes by type). Its read/write
overrides use the same tracker keys plus these counts (key names not read).

### bee_genetics: Mutation roll

Mutation (core, species pair to result): fields chance (int, percent), species0, species1, template (the
result genome's allele array), a list of conditions, special condition strings, isSecret.

Roll (Mutation.getChance, then the breeding roll in Bee.mutateSpecies):
1. processed = chance (a percent, 0 to 100 scale).
2. for each condition in order: processed *= condition.getChance(world, x, y, z, allele0, allele1, genome0,
   genome1); if processed == 0 return 0 at once.
3. A mutation fires when chance > nextFloat * 100 (the roll is only drawn when chance > 0).

SpeciesRoot.getCombinations(p0, p1, shuffle): the mutations whose species pair matches p0/p1 in either order,
shuffled when asked. Bee.mutateSpecies walks them in that order and the first success wins.

Bee mutation chance (BeeMutation.getChance(housing, a0, a1, g0, g1)):
1. processed = Mutation.getChance (base chance times the condition gates above). If <= 0 return 0.
2. processed *= housing.getMutationModifier(g0, g1, processed).
3. return processed * mode.getMutationModifier(g0, g1, processed) (mode values: EASY 2.0, NORMAL 1.0, HARD 0.75,
   HARDCORE 0.5, INSANE 0.2).
The research boost (Mutation path in mutateSpecies): if the tracker has researched the mutation,
boost = chance * (Config.researchMutationBoostMultiplier - 1), capped at Config.maxResearchMutationBoostPercent,
and chance += boost. Config values not read: the port needs them from the config file in the Forestry source.

EnumMutateChance.rateChance(percent) is only the display colour: >= 20 HIGHEST, >= 15 HIGHER, >= 12 HIGH,
>= 10 NORMAL, >= 5 LOW, else LOWEST.

### bee_genetics: Mutation conditions

All conditions return 1.0 or 0.0 (gates), except as noted; they multiply the chance.
- Temperature (min, max): biome temperature (EnumTemperature.getFromBiome of the world biome at x, z) ordinal
  between min and max inclusive -> 1 else 0.
- Humidity (min, max): EnumHumidity.getFromValue(biome rainfall) ordinal between min and max -> 1 else 0.
- Biome (types): BiomeDictionary.isBiomeOfType for any listed type -> 1 else 0.
- Daytime (flag): world.isDaytime() == flag -> 1 else 0.
- Time limited (start, end, DayMonth): today equals the start or the end day and month -> 1; else between start
  and end -> 1; else 0.
- Requires resource (block, meta): walking down from y-1 at x, z, skip tiles that are IBeeHousing; the first
  other block must equal block+meta (ItemStackUtil.equals) -> 1 else 0.
- Requires resource ore dictionary (name): match by ore dictionary; body not read.
Mutation builder helpers (restrictTemperature, restrictHumidity, restrictBiomeType, requireDay, requireNight,
restrictDateRange, requireResource, addMutationCondition) map one-to-one to these conditions.

### bee_genetics: Bee mating and offspring

Bee holds genome (IBeeGenome), mate (IBeeGenome, the drone's genome, null until mated), isNatural (true),
generation (0). Bee.mate(individual): mate = that individual's genome (only for bees).

createOffspring(housing, generation), in this order (RNG order matters):
1. parent1 = queen's chromosomes; parent2 = mate's chromosomes.
2. mutated1 = mutateSpecies(housing, queen genome, mate genome). If not null, parent1 = mutated1.
3. mutated2 = mutateSpecies(housing, mate genome, queen genome). If not null, parent2 = mutated2.
4. for each slot i where both parents have a chromosome: chromosomes[i] = Chromosome.inheritChromosome(rand, p1[i], p2[i]).
5. return Bee(BeeGenome(chromosomes), isNatural = mode.isNaturalOffspring(queen) = queen.isNatural(), generation).

Bee.spawnDrones(housing): none if no mate. count = mode.getFinalFertility(queen) (see Drones); count <= 0 -> 1.
Each drone is createOffspring(housing, 0), and is forced natural (setIsNatural(true)). Returns the list or null when empty.

Bee.spawnPrincess(housing): none if no mate; none if mode.isFatigued(queen, housing); else
createOffspring(housing, queen generation + 1).

Bee.canSpawn() = mate != null.

Item stacks (BeeHelper.getMemberStack(individual, type)): type QUEEN, PRINCESS, DRONE, LARVAE map to the four
item ids (ItemBeeGE). For a queen with no mate, mate is set to the queen itself first. The stack's NBT is the
bee's writeToNBT compound. BeeHelper.getType(stack) reads the item back (NONE for other items).
isMated(stack) and isDrone(stack) read the same NBT. BeeHelper.getBee(world, genome[, mate]) makes a new bee.

Bee NBT (Bee.writeToNBT): IndividualLiving keys (Health, MaxH, Genome, Mate) plus "NA" = false only when not
natural, and "GEN" = generation only when > 0. Bee.readFromNBT: with no compound, the genome is the FOREST
template; otherwise reads NA, GEN, Genome (BeeGenome.fromNBT) and Mate; without Genome the FOREST template.

### bee_genetics: Species mutation in breeding

Bee.mutateSpecies(housing, genomeOne, genomeTwo), called for each parent (so once per child):
1. A coin flip (world random nextBoolean) picks the species pair:
   true: allele0 = genomeOne species primary, allele1 = genomeTwo species secondary, genome0 = one, genome1 = two.
   false: allele0 = genomeTwo species primary, allele1 = genomeOne species secondary, genome0 = two, genome1 = one.
2. The owner's tracker (housing owner profile) gives the candidates: getCombinations(allele0, allele1, shuffle = true).
3. For each candidate (a BeeMutation): chance = beeMutation.getChance(housing, allele0, allele1, genome0, genome1).
   If chance > 0: apply the research boost if researched; then if chance > nextFloat * 100:
   tracker.registerMutation(mutation) and return templateAsChromosomes(mutation.getTemplate()) (the
   whole genome of the result species replaces the parent).
4. No success: return null (parent unchanged).
A candidate with chance <= 0 draws no random number.

### bee_genetics: Drones, princesses and fertility

Fertility of the queen: genome.getFertility() (the active Fertility value, 1 to 4).
BeekeepingMode.getFinalFertility(queen): toCreate = fertility; if the mode reduces fertility (HARDCORE, INSANE),
toCreate = new Random().nextInt(toCreate) (0 to fertility-1, a fresh random, not the world's).
Then the drone count is at least 1 (see spawnDrones).

BeekeepingMode.isFatigued(queen, housing): false if the mode cannot fatigue (EASY); false if the queen is
natural; else true when queen.generation > 96 + rand.nextInt(6) + rand.nextInt(6) AND
rand.nextFloat() < 0.02 * housing.getGeneticDecay(queen genome, 1.0). Two int draws come before the float.

mayMultiplyPrincess(queen) = true for every mode.

### bee_genetics: Beekeeping modes

BeekeepingMode (name, mutation modifier, lifespan modifier, production (speed) modifier, reducesFertility, canFatigue):
- EASY: 2.0, 1.0, 1.0, no reduce, no fatigue.
- NORMAL: 1.0, 1.0, 1.0, no reduce, fatigue.
- HARD: 0.75, 1.5, 1.0, no reduce, fatigue.
- HARDCORE: 0.5, 5.0, 0.8, reduce, fatigue.
- INSANE: 0.2, 10.0, 0.6, reduce, fatigue.
Each mode's bee modifier (BeekeepingModeBeeModifier, a DefaultBeeModifier) returns these constants for
mutation, lifespan and production, ignoring the housing's value (the housing multiplies around them).

Overworked (isOverworked(queen, housing)): p = housing production modifier (genome, 1.0). True when p > 16 and
nextFloat * 100 < 0.01 * (p*p - 100). Called at the start of produceStacks: a true result sets the bee to not natural.

Ignoble decay (isDegenerating(queen, offspring, housing)): m = housing mutation modifier (queen genome, queen mate,
1.0). True when m > 10 and nextFloat * 100 < 0.4 * (m*m - 100). The offspring argument is unused. The call site
is the apiary logic (not in this slice).

isNaturalOffspring(queen) = queen.isNatural().

### bee_genetics: Produce per cycle

Bee.produceStacks(housing), in order:
1. housing null or mode null: log a warning and return null.
2. primary = genome.getPrimary(), secondary = genome.getSecondary().
3. if mode.isOverworked(this, housing): setIsNatural(false).
4. housingMod = housing.createBeeHousingModifier's production modifier (genome, 1.0); modeMod = mode bee modifier production (genome, 1.0).
5. speed = genome.getSpeed() * housingMod * modeMod.
6. primary products: for each (item, p): drop when nextFloat < p * speed.
7. secondary products: for each (item, p): drop when nextFloat < Math.round(p / 2.0) * speed. Math.round
   rounds half up, so p < 1.0 never drops (round(p/2) = 0); p = 1.0 gives 1; the drop chance is then 1 * speed.
8. specialties only if primary.isJubilant(genome, housing) AND secondary.isJubilant(genome, housing): each
   specialty (item, q): drop when nextFloat < q * speed.
9. return genome.getFlowerProvider().affectProducts(world, bee, x, y, z, products) (flower provider not read).

getProduceList: primary product items, then secondary items not already in the list (ItemStack equal). getSpecialtyList:
primary specialty items only.

Speed with the cycle is one multiply; there is no other gain or loss.

### bee_genetics: Climate, tolerance and work checks

Bee.getCanWork(housing) returns the set of error states (empty = can work). With W = world, B = biome:
- IS_RAINING: W raining and B can rain or snow and not canFlyInRain (= genome tolerant flyer OR housing sealed).
- Daytime (W is day): NOT_NIGHT if not canWorkDuringDay (= species not nocturnal OR genome NOCTURNAL).
- Night: NOT_DAY if not canWorkAtNight (= species nocturnal OR genome NOCTURNAL OR housing self-lighted).
- Light (housing block light value): above 11: NOT_GLOOMY if not canWorkDuringDay; at or below 11: NOT_BRIGHT if
  not canWorkAtNight.
- NO_SKY: the dimension has sky, the housing cannot see the sky, and not canWorkUnderground (= genome CAVE_DWELLING
  OR housing sunlight simulated). (Tested as: not hasNoSky and not canBlockSeeTheSky and not underground-ok.)
- Temperature: isWithinLimits(actual temperature, primary species temperature, genome TEMPERATURE_TOLERANCE).
  Outside: TOO_COLD if species temperature ordinal > actual ordinal, else TOO_HOT.
- Humidity: isWithinLimits(actual humidity, primary species humidity, genome HUMIDITY_TOLERANCE). Outside:
  TOO_ARID if species humidity ordinal > actual, else TOO_HUMID.
isWithinLimits is IClimateHelper (AlleleManager.climateHelper); the implementation was not found. Its band is
the tolerance per the EnumTolerance names (see Allele values); confirm before relying on it.

isSuitableClimate(temperature, humidity) (tooltip biome list): isWithinLimits(temp, humid, species temp,
tolerance temp, species humidity, tolerance humidity). isSuitableBiome(biome) = null false; else the biome's
temperature (EnumTemperature.getFromBiome) and humidity (getFromValue of its rainfall) through isSuitableClimate.

Work checks run as a set: any error state stops the housing's cycle and is shown to the player.

### bee_genetics: Jubilance

Species jubilance is a provider (IJubilanceProvider) chosen per species; the factory makes it.
- Default (JubilanceDefault): housing temperature == species temperature AND housing humidity == species humidity.
- Hermit (JubilanceProviderHermit, extends default's type): jubilant when no EntityLiving is in the genome's
  territory range (AlleleEffect.getEntitiesInRange(genome, housing, EntityLiving)). The range helper is not read.
- Requires resource (JubilanceRequiresResource(block, meta)): walking down from housing y-1, skipping tiles that
  are IBeeHousing, the first other block must equal block+meta (ItemStackUtil.equals).
Specialty products need both primary and secondary to be jubilant (see Produce per cycle, step 8).

### bee_genetics: Bee variation

BeeVariation (abstract, wraps an IBeeDefinition): copies the template, runs initializeTemplate, then builds the
genome from it (templateAsGenome). getIndividual() = new Bee(genome). getMemberStack(type) = the BeeHelper stack.
RainResist (a variation) sets TOLERANT_FLYER = true in the template (AlleleHelper.set, bool). So the rain-resistant
variant is a bee whose genome has the tolerant flyer gene; its other genes are the base species template.

### bee_genetics: Species data (refer to map_bees)

Species come from BeeDefinition (map_bees ## Bee species; 44 rows). Factory: BeeFactory.createSpecies(uid,
dominant, authority, unlocalizedName, unlocalizedDescription, branch, binomial, primaryColor, secondaryColor)
creates an AlleleBeeSpecies with the dominance flag and registers it in the SPECIES chromosome type.
BeeHelper.registerTemplate(identifier, template) stores a species template (the default genome per species).
BeeHelper.registerMutation(mutation) adds to the mutation list. Branch definitions (BeeBranchDefinition) were not read.

### bee_genetics: Mutation table (refer to map_bees)

The 58 mutations (map_bees ## Bee mutations) are BeeMutation objects: parent species pair, chance (percent),
conditions as above, and a result template. Registration is via BeeMutationFactory.createMutation(parent0,
parent1, result template, chance) and BeeHelper.registerMutation. The template gives the child's whole genome.
