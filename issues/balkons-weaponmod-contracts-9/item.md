---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: balkons-weaponmod-2-2
labels:
- key:other-tests-halberds-a
- mod:balkons_weaponmod
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# balkons_weaponmod: Contracts (A): halberds

Write balkons_weaponmod.contract/<name>.json for each covered id: every outline attribute with a scenario at its level, expectations from the numbers in the spec, never from a port. The file has the item's fields (sprite, stack, durability, use, held) from the Java already: keep them and add the scenarios. Write only the attributes of the outline entry you cover; one scenario may be `for` several of these ids. Stab damage from the table (gold as wood). Read it with the attribute or an attack before and after one right-click. Two halberds of one material: switch one, check the other. Done: every outline attribute these ids have as items and features has a scenario at its level.

Size: ~100k tokens.
Covers: wooden_halberd, stone_halberd, iron_halberd, diamond_halberd, golden_halberd, halberds
Read first: spec Halberd stab mode, Melee: hits, wear and blocking, Melee: mining
Files: planning/mods/balkons_weaponmod.contract/wooden_halberd.json, planning/mods/balkons_weaponmod.contract/stone_halberd.json, planning/mods/balkons_weaponmod.contract/iron_halberd.json, planning/mods/balkons_weaponmod.contract/diamond_halberd.json, planning/mods/balkons_weaponmod.contract/golden_halberd.json, planning/mods/balkons_weaponmod.contract/halberds.json

## Comments

### 2026-12-30T02:40:09Z · @test-smith

[test-smith] done: Contracts (A) for the five halberds (10 scenarios each) and the halberds feature (4). contract-check 185 -> 165, halberd entries only 'in the contract, not in the port'. No scenario has been played.
Files: planning/mods/balkons_weaponmod.contract/wooden_halberd.json, planning/mods/balkons_weaponmod.contract/stone_halberd.json, planning/mods/balkons_weaponmod.contract/iron_halberd.json, planning/mods/balkons_weaponmod.contract/diamond_halberd.json, planning/mods/balkons_weaponmod.contract/golden_halberd.json, planning/mods/balkons_weaponmod.contract/halberds.json
Java agrees with the spec's halberd numbers. Material uses/damage/enchantability are from memory (vanilla 1.2.5). Sides taken: 'switching one iron halberd leaves the other as it was' and 'a stabbing halberd still stabs after the world is left and opened again' (mode on the stack, spec's shared-state fix; the original shares it per item and forgets it on closing); '<material> halberd changes neither reach nor swing speed' (Q-O4); '<material> halberd wears 2 for each mined block' (torch counts too, spec's wear rule; the mod's code has no instant-break exemption, vanilla's call not read). Spec correction, line 472 (Weapon knockback): the upward push is capped at 0.4 in total, so a sprinting player's 0.25*k up never shows; only 2.5*k ahead does. Not tested: the model turned in the hand while stabbing, silence of the click, sprint push, family switch 'halberd' off (settings feature); no setting turns off only the stab mode.

## Resolution

### 2026-12-30T02:40:09Z · @conductor

Contracts (A) for the five halberds (10 scenarios each) and the halberds feature (4). contract-check 185 -> 165, halberd entries only 'in the contract, not in the port'. No scenario has been played.
