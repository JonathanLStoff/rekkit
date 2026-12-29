---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: gravity-gun-2-2
labels:
- key:items-test-b-gravity-gun
- mod:gravrust_gun
- role:test-smith
- step:2
- ticket
closed: 2026-12-28
closed_by: conductor
---

# gravrust_gun: Contract for gravrust_gun (contract_b)

Write planning/mods/gravrust_gun.contract_b/gravrust_gun.json from the Java and the outline: name "GravRust Gun", no extra tooltip line, sprite gravigun/items.png#0, max_stack 1, durability null, and a level 2 scenario for every attribute of gravrust_gun in the outline. Scenarios for the clicks: with the gun held, attacking a block leaves it, using a chest opens no screen, attacking a mob leaves its health. A block more than 4 blocks away must stay put; a mob 8 blocks away comes in. Done: the file parses, every attribute is in some scenario's covers, and make contract-check lists only missing work of builders for it.

Size: ~70k tokens.
Covers: gravrust_gun
Read first: spec Gun items, Gun recipes, Held gun stops normal clicks, 2.4 Pick up, 2.5 Pull from a distance, 2.7 Launch
Java: ItemGraviGun:7-52, CommonProxy#initModPart
Files: planning/mods/gravrust_gun.contract_b/gravrust_gun.json

## Comments

### 2026-12-28T16:02:26Z · @test-smith

[test-smith] done: Wrote contract_b/gravrust_gun.json: facts and 19 level 2 scenarios covering all 10 attributes. None has been played: the port has no gun item yet.
Files: planning/mods/gravrust_gun.contract_b/gravrust_gun.json
STATUS: done
TESTS: 19 scenarios added, 0 played (no item in the port, and no horizon-ctl source in this worktree). cargo test passes (1 existing test, none added).
E2E: dry-run FAIL: creative_tab/gravrust_gun.json names gravrust_gun:gravrust_gun, which is not an item of the mod yet (content-author's work). make e2e-gen: nothing new.
CONTRACT-CHECK: exits 1 with only 2 lines, both guns 'missing -> content-author'. I did not establish that it reads contract_b, so it may not have validated my steps.
INDEPENDENCE: I did not open writer A's folder, but the brief itself printed the titles of the 14 scenarios already in the contract, and I read them before writing. The two writers are therefore not fully independent on which cases to cover. I did not run contract-compare.
Most click scenarios carry a control (a stick in hand, or a nearer target), so an inert gun fails them.
TO CONFIRM ON THE FIRST RUN (assumptions of mine, not from the Java): `ctl ui` lists 'slot-' for the merchant screen; `wait` and clicks work under tick freeze; inventory slot 36 is hotbar 0 in the open inventory (copied from inrustrialcraft_2 unknown_seeds); the give message is 'Gave 2 [GravRust Gun]'; the photo regions, above all the left-arm one, which I computed from a 70 degree field of view at 16:9.
UNTESTED:
- No extra tooltip line: only shown to differ from the supercharged gun's tooltip, plus empty lore. Another stray line would pass; look at the photo.
- Custom model in the hand against the flat sprite: the photo proves something is drawn, not which model. Same for the exact sprite in the inventory and on the ground. Needs the parity-critic's eye.
- Arm pose in first person (must stay idle) and in the inventory figure: no scenario.
- Mounting, shearing, item frames, doors, buttons, no arm swing, no cracks: no scenario; trader, chest, lever and fence gate stand for the use cases.
- Pick-up of each special block kind (chest type, slabs, anvil, cake, TNT, ice) and fuel: not attributes of this item.

## Resolution

### 2026-12-28T16:02:26Z · @conductor

Wrote contract_b/gravrust_gun.json: facts and 19 level 2 scenarios covering all 10 attributes. None has been played: the port has no gun item yet.
