---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: downright-abject-wax
labels:
- mod:forestry
- step:1
closed: 2026-12-28
closed_by: conductor
---

# forestry spec slice: bee_genetics

## Description

Part mode on the slice bee_genetics: files in target/fleet/parts/forestry_slices/bee_genetics.txt, brief in target/fleet/prompts/forestry-slice.md

## Comments

### 2026-12-28T07:17:49Z · @spec-writer

[spec-writer] done: Genome model and bee genetics outlined: 13 features, 9 tickets (1250k tokens). Keys: bee_genetics-alleles, -genome, -individual, -mutation, -breeding, -bee-produce, -bee-species, -bee-mutations, -bee-variation.
Files: planning/mods/forestry.parts/bee_genetics.md, planning/mods/forestry.parts/bee_genetics.features.json, planning/mods/forestry.tickets/bee_genetics.json
Counts: blocks 0, items 0, features 13, multiblocks 0, entities 0, tickets 9 (1250k tokens, all step 3, domain-builder-pro, no contract tickets since no blocks or items). Keys for other slices: bee_genetics-genome (mods/forestry/src/genetics/), bee_genetics-mutation, bee_genetics-bee-species; no keys from other slices depended on. Read: core/genetics Chromosome, Genome, Individual, IndividualLiving, BreedingTracker, SpeciesRoot.getCombinations, mutations (6 conditions); apiculture/genetics Bee, BeeGenome, BeeHelper, BeeFactory, BeeMutation, BeeMutationFactory, BeekeepingMode, Jubilance (4), BeeVariation; ApiaristTracker outline only; api EnumBeeChromosome, IBeeGenome, IClimateHelper, EnumAllele. Unread: BeeBranchDefinition, BranchBees, HiveDrop, DefaultBeeIcon*, ClimateHelper implementation (not found by name), MutationConditionRequiresResourceOreDict getChance, Genome#checkChromosomes, Config values, the flower provider affectProducts, BeeGenome getToleranceHumid body. Not run per brief: make fleet-tickets CHECK=1, make fleet-inbox.

### 2026-12-28T07:18:49Z · @spec-writer

[spec-writer] done: Genome model and bee genetics outlined: 13 features, 9 tickets (1250k tokens). Keys: bee_genetics-alleles, -genome, -individual, -mutation, -breeding, -bee-produce, -bee-species, -bee-mutations, -bee-variation.
Files: planning/mods/forestry.parts/bee_genetics.md, planning/mods/forestry.parts/bee_genetics.features.json, planning/mods/forestry.tickets/bee_genetics.json
Counts: blocks 0, items 0, features 13, multiblocks 0, entities 0, tickets 9 (1250k tokens, all step 3, domain-builder-pro, no contract tickets since no blocks or items). Keys for other slices: bee_genetics-genome (mods/forestry/src/genetics/), bee_genetics-mutation, bee_genetics-bee-species; no keys from other slices depended on. Read: core/genetics Chromosome, Genome, Individual, IndividualLiving, BreedingTracker, SpeciesRoot.getCombinations, mutations (6 conditions); apiculture/genetics Bee, BeeGenome, BeeHelper, BeeFactory, BeeMutation, BeeMutationFactory, BeekeepingMode, Jubilance (4), BeeVariation; ApiaristTracker outline only; api EnumBeeChromosome, IBeeGenome, IClimateHelper, EnumAllele. Unread: BeeBranchDefinition, BranchBees, HiveDrop, DefaultBeeIcon*, ClimateHelper implementation (not found by name), MutationConditionRequiresResourceOreDict getChance, Genome#checkChromosomes, Config values, the flower provider affectProducts, BeeGenome getToleranceHumid body. Not run per brief: make fleet-tickets CHECK=1, make fleet-inbox.

### 2026-12-28T07:18:49Z · @conductor

Report filed, status not changed to done: issuectl close fo-s-bee-genetics: Error: validation: issue fo-s-bee-genetics already has a closing status (done); use `update` to change status. Redo this work when the issue is ready (make fleet-ready).

## Resolution

### 2026-12-28T07:17:49Z · @conductor

Genome model and bee genetics outlined: 13 features, 9 tickets (1250k tokens). Keys: bee_genetics-alleles, -genome, -individual, -mutation, -breeding, -bee-produce, -bee-species, -bee-mutations, -bee-
