---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: balkons-weaponmod-2-2
labels:
- key:other-tests-muskets-a
- mod:balkons_weaponmod
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# balkons_weaponmod: Contracts (A): muskets, their parts and reloading

Write balkons_weaponmod.contract/<name>.json for each covered id: every outline attribute with a scenario at its level, expectations from the numbers in the spec, never from a port. The file has the item's fields (sprite, stack, durability, use, held) from the Java already: keep them and add the scenarios. Write only the attributes of the outline entry you cover; one scenario may be `for` several of these ids. Timings from 'Reloading' with a few ticks of room. The round is still there after the reload and gone after the shot. Spread: several shots at a wall, at once and after 20 ticks. The bullet entity is in musket_bullet.json. reloading.json holds what all five guns share. Done: every outline attribute these ids have as items and features has a scenario at its level.

Size: ~140k tokens.
Covers: musket, musket_bayonet, musket_barrel, musket_round, gun_stock, reloading
Read first: spec Reloading, Guns: musket, bayonet, blunderbuss, Melee: hits, wear and blocking
Files: planning/mods/balkons_weaponmod.contract/musket.json, planning/mods/balkons_weaponmod.contract/musket_bayonet.json, planning/mods/balkons_weaponmod.contract/musket_barrel.json, planning/mods/balkons_weaponmod.contract/musket_round.json, planning/mods/balkons_weaponmod.contract/gun_stock.json, planning/mods/balkons_weaponmod.contract/reloading.json

## Comments

### 2026-12-30T03:21:06Z · @test-smith

[test-smith] done: A contracts of the musket group written from the Java: musket 13 scenarios, musket_bayonet 14, musket_round 6, musket_barrel 2, gun_stock 2, reloading 26 (the shared reload rules on all five guns). contract-check 90 before, see notes for after. Nothing was played.
Files: planning/mods/balkons_weaponmod.contract/musket.json, planning/mods/balkons_weaponmod.contract/musket_bayonet.json, planning/mods/balkons_weaponmod.contract/musket_barrel.json, planning/mods/balkons_weaponmod.contract/musket_round.json, planning/mods/balkons_weaponmod.contract/gun_stock.json, planning/mods/balkons_weaponmod.contract/reloading.json
contract-check 90 -> 71; what is left for these items is only that the port lacks them. The reload state is kept in a static map by stack object and the length of a use in a field on the item: the scenarios ask for the spec's fix (per stack, kept over a relog). Musket feature attribute 'aiming 20 ticks narrows the spread' is covered in musket.json. No spec line contradicts the Java. Not covered: a creative musket at more than 246 wear stays loaded after a shot in the original (its reset is skipped with the kick and creative takes no wear); wear 246 and 247, where old and new break rules differ; sounds, smoke and flame (a person's check); recipes with worn ingredients.

## Resolution

### 2026-12-30T03:21:06Z · @conductor

A contracts of the musket group written from the Java: musket 13 scenarios, musket_bayonet 14, musket_round 6, musket_barrel 2, gun_stock 2, reloading 26 (the shared reload rules on all five guns). co
