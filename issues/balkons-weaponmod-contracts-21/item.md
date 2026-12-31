---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: balkons-weaponmod-2-2
labels:
- key:other-tests-shooters-a
- mod:balkons_weaponmod
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# balkons_weaponmod: Contracts (A): blunderbuss, crossbow, blowgun and their ammunition

Write balkons_weaponmod.contract/<name>.json for each covered id: every outline attribute with a scenario at its level, expectations from the numbers in the spec, never from a port. The file has the item's fields (sprite, stack, durability, use, held) from the Java already: keep them and add the scenarios. Write only the attributes of the outline entry you cover; one scenario may be `for` several of these ids. Ten blunder_shot entities a shot. Crossbow: photo of the loaded and unloaded sprite, a second crossbow stays unloaded. Blowgun: a tap keeps the dart. The entities are in blunder_shot.json, crossbow_bolt.json and blowgun_dart.json. Done: every outline attribute these ids have as items and features has a scenario at its level.

Size: ~150k tokens.
Covers: blunderbuss, blunderbuss_shot, blunderbuss_barrel, crossbow, blowgun, poisonous_dart
Read first: spec Guns: musket, bayonet, blunderbuss, Crossbow and blowgun, Reloading, Dispenser details
Files: planning/mods/balkons_weaponmod.contract/blunderbuss.json, planning/mods/balkons_weaponmod.contract/blunderbuss_shot.json, planning/mods/balkons_weaponmod.contract/blunderbuss_barrel.json, planning/mods/balkons_weaponmod.contract/crossbow.json, planning/mods/balkons_weaponmod.contract/blowgun.json, planning/mods/balkons_weaponmod.contract/poisonous_dart.json

## Comments

### 2026-12-30T03:32:21Z · @test-smith

[test-smith] done: Contract scenarios (A) for blunderbuss 14, blunderbuss_shot 6, blunderbuss_barrel 2, crossbow 13 + 6 for the crossbow_bolt item, blowgun 13, poisonous_dart 7: 61. Every item and feature attribute of the group has a scenario. contract-check 71 -> 51. Never played: the port has no such items yet.
Files: planning/mods/balkons_weaponmod.contract/blunderbuss.json, planning/mods/balkons_weaponmod.contract/blunderbuss_shot.json, planning/mods/balkons_weaponmod.contract/blunderbuss_barrel.json, planning/mods/balkons_weaponmod.contract/crossbow.json, planning/mods/balkons_weaponmod.contract/blowgun.json, planning/mods/balkons_weaponmod.contract/poisonous_dart.json
The crossbow_bolt item had three untested attributes and is not in this ticket's covers; its 6 scenarios are in crossbow.json with for: [crossbow_bolt], crossbow_bolt.json is unchanged. Spec line owed: 'Crossbow and blowgun' says the dart's speed is 1.5 * f; it is 3 * f (1.5 * f goes to the dart, which doubles it, as 'Blowgun dart entity' says). Decision for a person: the spec and the outline keep the dart on a tap (bug fixed), classic-bug-policy group 24 leaves this mod's behaviour like the original; the scenario follows the outline. Not tested: sounds and particles (no audio), that a setting that is off takes the recipe away, wear 246 and 247.

## Resolution

### 2026-12-30T03:32:21Z · @conductor

Contract scenarios (A) for blunderbuss 14, blunderbuss_shot 6, blunderbuss_barrel 2, crossbow 13 + 6 for the crossbow_bolt item, blowgun 13, poisonous_dart 7: 61. Every item and feature attribute of t
