---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: balkons-weaponmod-2-2
labels:
- key:entities-tests-thrown-a
- mod:balkons_weaponmod
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# balkons_weaponmod: Contracts (A): spear, javelin, knife, flail

Write balkons_weaponmod.contract/<name>.json for each covered id: every outline attribute with a scenario at its level, expectations from the numbers in the spec. Throw with the items (give, look, use). Wear: read the picked-up stack's damage after a hit (spear +1, knife +2). Break: give a spear with one durability left. Flail: distance of the ball to the player after 40 ticks (at most 6 blocks), gone after changing the held slot, none left after a chunk reload. File names are the entities' ids (`spear`, not `wooden_spear`). Done: every outline attribute of these ids has a scenario at its level. Files that are already there hold an item's fields of the same id (sprite, max_stack, use): keep them.

Size: ~140k tokens.
Covers: spear, javelin, knife, flail
Read first: spec Thrown spear entity, Thrown javelin entity, Thrown knife entity, Flail ball entity, Flail ball and chain drawing
Files: planning/mods/balkons_weaponmod.contract/spear.json, planning/mods/balkons_weaponmod.contract/javelin.json, planning/mods/balkons_weaponmod.contract/knife.json, planning/mods/balkons_weaponmod.contract/flail.json

## Comments

### 2026-12-30T02:18:01Z · @test-smith

[test-smith] done: Writer-A contracts for spear (9 scenarios), knife (9), javelin (13), flail (11), every outline attribute of the four covered at its level. contract-check: 221 problems, none of them about these files' shape. Nothing was played.
Files: planning/mods/balkons_weaponmod.contract/spear.json, planning/mods/balkons_weaponmod.contract/knife.json, planning/mods/balkons_weaponmod.contract/javelin.json, planning/mods/balkons_weaponmod.contract/flail.json
Spec corrections (planning/mods/balkons_weaponmod.md): (1) Thrown knife entity, line 380, 'until it has first touched ground ... silent in water': entering water also counts as touched, so the knife stops spinning and whirring there for good. (2) Flail ball entity, line 385, 'then it is pulled back': only once the swing has ended or it is 2.5 blocks from its point; before that it flies on with its motion unchanged. (3) line 387, 'any block it lands in lets go next tick': it lets go in the same tick. (4) Spear/knife wear: they break only when wear would go PAST the maximum (wood spear at 58 survives a hit with 59); today's rule breaks at the maximum. Tested only where both agree (spear at 59, knife at 28). (5) Spear/knife in creative: the original may share the held stack with the thrown one, so a hit could wear it; not tested. Not scriptable, a person's check: shaft lengths, knife's spin (a modern entity clamps its pitch to 90) and whir, same texture for all spears, the flail's chain. No scenario depends on the open question about vanilla's spear: only balkons_weaponmod ids are used and no spear is crafted. Two-player flail scenario is skipped until the harness has a second player (with: harness_second_player_step).

## Resolution

### 2026-12-30T02:18:01Z · @conductor

Writer-A contracts for spear (9 scenarios), knife (9), javelin (13), flail (11), every outline attribute of the four covered at its level. contract-check: 221 problems, none of them about these files'
