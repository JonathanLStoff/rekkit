---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: gravity-gun-2-2
labels:
- key:items-test-b-supercharged-gravity-gun
- mod:gravrust_gun
- role:test-smith
- step:2
- ticket
closed: 2026-12-28
closed_by: conductor
---

# gravrust_gun: Contract for supercharged_gravity_gun (contract_b)

Write planning/mods/gravrust_gun.contract_b/supercharged_gravity_gun.json from the Java and the outline: name "GravRust Gun", tooltip line "Supercharged", sprite gravigun/items.png#1, max_stack 1, durability null, and a level 2 scenario for every attribute of supercharged_gravity_gun in the outline. Scenarios for the clicks: with the gun held, attacking a block leaves it, using a chest opens no screen, attacking a mob leaves its health. Pull a full block from more than 4 and less than 15 blocks. Done: the file parses, every attribute is in some scenario's covers, and make contract-check lists only missing work of builders for it.

Size: ~70k tokens.
Covers: supercharged_gravity_gun
Read first: spec Gun items, Gun recipes, Held gun stops normal clicks, 2.4 Pick up, 2.5 Pull from a distance, 2.7 Launch
Java: ItemGraviGun:7-52, CommonProxy#initModPart
Files: planning/mods/gravrust_gun.contract_b/supercharged_gravity_gun.json

## Comments

### 2026-12-28T16:05:23Z · @test-smith

[test-smith] done: contract_b/supercharged_gravity_gun.json written: item facts and 16 level 2 scenarios covering all 10 attributes. None has been played in a game yet; the custom hand model and the bow arms are only weakly tested.
Files: planning/mods/gravrust_gun.contract_b/supercharged_gravity_gun.json
STATUS: done
TESTS: 16 scenarios added, not played (no port of the item and no built game here). cargo test on mods/gravrust_gun passes (1 test, not mine).
CONTRACT CHECK: `make contract-check` does not read contract_b. I ran contract_check.py --contract on a scratch copy of the outline with only my file beside it: the only line for this item is [missing -> content-author]. Removing one scenario from that copy made the check report the uncovered attribute. An unknown step kind put into it was NOT reported, so step syntax is unchecked.
E2E: dry-run FAILS, before it reaches any scenario: creative_tab/gravrust_gun.json names gravrust_gun:gravrust_gun, which is not an item of the mod yet (builders' work, not this file).
NOT RUN: make e2e-gen, because it writes mods/gravrust_gun/tests/e2e_actions.json, which is not a file of this ticket.
UNTESTED / WEAK:
- Custom model in the hand: the photo proves something without magenta is drawn in the hand and on the ground, not that the hand shows the custom model rather than the flat sprite. The inventory sprite is left to contract-check's pixel comparison.
- Bow arms in third person: the photo differs from an empty hand, which any held item would cause. It does not prove the pose.
- Off-hand gun does nothing: not in this item's attributes, no scenario.
UNPROVEN HARNESS ASSUMPTIONS, look here first if a scenario fails: the tooltip step expects ctl `ui` to list the hovered tooltip after click_slot; the screen steps expect the ctl `screen` reply to contain container/merchant/enchant for an open screen (only `container` is seen in other contracts); the name step uses a tellraw selector on a dropped gun; look-at-block must aim at blocks up to 18 away.
FOR THE COMPARISON: with grabChestTypeAllowed 1 (the default), using a chest within 4 blocks lifts it (EntityHelper#tryGrab), so my scenario expects no screen and the chest in flight, not the chest left in place. The outline's title 'using a chest ... does nothing to them' disagrees with that.
INDEPENDENCE: I did not open the other writer's folder, but I did see two things from it: my brief listed its 16 scenario titles for this item, and a grep for expect_photo examples over planning/mods/*.contract printed fragments of its block_look_* photo steps (about the block in flight, not this item). My scenario split resembles those titles; the steps and numbers are from the Java and the spec.

## Resolution

### 2026-12-28T16:05:24Z · @conductor

contract_b/supercharged_gravity_gun.json written: item facts and 16 level 2 scenarios covering all 10 attributes. None has been played in a game yet; the custom hand model and the bow arms are only we
