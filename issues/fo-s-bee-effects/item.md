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

# forustry spec slice: bee_effects

## Description

Part mode on the slice bee_effects: files in target/fleet/parts/forestry_slices/bee_effects.txt, brief in target/fleet/prompts/forestry-slice.md

## Comments

### 2026-12-28T07:36:43Z · @spec-writer

[spec-writer] done: bee_effects slice: 19 effect features (effect_<name>, L3/L4/L5 attributes), 1 base ticket and 4 group tickets (hurts, helps, blocks, makes), all validated by make fleet-tickets CHECK=1 with no bee_effects lines.
Files: planning/mods/forestry.parts/bee_effects.md, planning/mods/forestry.parts/bee_effects.features.json, planning/mods/forestry.tickets/bee_effects.json
Counts: blocks 0, items 0, features 19 (effect_none, effect_festive_easter, aggressive, heroic, misanthrope, ignition, creeper, beatific, drunkard, miasmic, repulsion, glacial, snowing, radioactive, fertile, reanimation, resurrection, mycophilic, exploration), entities 0, multiblocks 0, tickets 5 (bee_effects-base, bee_effects-hurts, bee_effects-helps, bee_effects-blocks, bee_effects-makes; no contract tickets because effects are features, not blocks or items). Keys of other slices depended on: bee_housing-beekeeping-logic (all five), bee_genetics-bee-mutations and bee_genetics-bee-variation (all five, both edit mods/forestry/src/bees/mod.rs). Miasmic: the brief said 1.4.7 only, but NEW has effectMiasmic as a Potion (poison, AlleleEffect.createAlleles line 51), so effect_miasmic is NEW's numbers, not version-tagged; the 1.4.7 AlleleEffectMiasmic rule is written up in the md as a variant only. Species carrying effects are listed in the md from map_bees.md; misanthrope, glacial, radioactive and miasmic have no species row. Unread: AlleleBeeSpecies.java and AlleleFlowers.java (species and flower alleles, not effects, belong to map_bees and bee_genetics); OLD AlleleEffectNone (body is only a constructor, 7 lines, not opened); the 1.4.7 Potion constant behind ll.u.H (miasmic old) is not confirmed in OLD.

## Resolution

### 2026-12-28T07:36:43Z · @conductor

bee_effects slice: 19 effect features (effect_<name>, L3/L4/L5 attributes), 1 base ticket and 4 group tickets (hurts, helps, blocks, makes), all validated by make fleet-tickets CHECK=1 with no bee_eff
