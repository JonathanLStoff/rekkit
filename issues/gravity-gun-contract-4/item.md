---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: gravity-gun-2-2
labels:
- key:items-test-supercharged-gravity-gun
- mod:gravrust_gun
- role:test-smith
- step:2
- ticket
closed: 2026-12-28
closed_by: conductor
---

# gravrust_gun: Contract for supercharged_gravity_gun (contract)

Write planning/mods/gravrust_gun.contract/supercharged_gravity_gun.json from the Java and the outline: name "GravRust Gun", tooltip line "Supercharged", sprite gravigun/items.png#1, max_stack 1, durability null, and a level 2 scenario for every attribute of supercharged_gravity_gun in the outline. Scenarios for the clicks: with the gun held, attacking a block leaves it, using a chest opens no screen, attacking a mob leaves its health. Pull a full block from more than 4 and less than 15 blocks. Done: the file parses, every attribute is in some scenario's covers, and make contract-check lists only missing work of builders for it.

Size: ~70k tokens.
Covers: supercharged_gravity_gun
Read first: spec Gun items, Gun recipes, Held gun stops normal clicks, 2.4 Pick up, 2.5 Pull from a distance, 2.7 Launch
Java: ItemGraviGun:7-52, CommonProxy#initModPart
Files: planning/mods/gravrust_gun.contract/supercharged_gravity_gun.json

## Comments

### 2026-12-28T16:00:02Z · @test-smith

[test-smith] done: Contract for supercharged_gravity_gun written: facts and 16 level 2 scenarios covering all 10 attributes. None has been played yet, since the item is not built.
Files: planning/mods/gravrust_gun.contract/supercharged_gravity_gun.json
STATUS: done
TESTS: 16 contract scenarios added, not played (no item to play them on). cargo test passes, with no Rust tests added.
CONTRACT-CHECK: exits 1 with 2 problems, both '[missing -> content-author] in the contract, not in the port', for gravrust_gun and supercharged_gravity_gun.
E2E: dry-run FAILS: data/gravrust_gun/horizon/creative_tab/gravrust_gun.json names gravrust_gun:gravrust_gun, which is not an item of the mod yet. It stopped there, so it has not validated the new scenarios' steps. Rerun it once the items exist. e2e-gen added nothing new.
UNTESTED: no attribute lacks a scenario. Weaker spots: the Supercharged tooltip line (text, grey, position) is judged by a person from photo_supercharged_gravity_gun_tooltip.png, because I found no step for reading tooltip text in the harness docs; the automatic check only sees that the picture changed. The hand model and arm pose also need their photos looked at. The 4 block pick-up limit is not tested at its edge, because with this gun a click past 4 blocks starts a pull.
SOURCE: 11 scenarios are adapted from the normal gun's contract in the same folder (gravrust_gun.contract/gravrust_gun.json), so a mistake there would be repeated here. The other 5 are new, from tryThrow lines 331 and 349 and playerTick lines 224-352: launch range 15, launch 1.2 times the normal gun's, block pull, chest and ice not pulled, mob pull. I did not open or see gravrust_gun.contract_b.

## Resolution

### 2026-12-28T16:00:02Z · @conductor

Contract for supercharged_gravity_gun written: facts and 16 level 2 scenarios covering all 10 attributes. None has been played yet, since the item is not built.
