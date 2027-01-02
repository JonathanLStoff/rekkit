---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: icbm-3-code
labels:
- mod:icbm
- role:test-smith
---

# rustbm: Minecart scenarios measured at the rail

## Description

## Comments

### 2026-12-28T11:03:38Z · @test-smith

[test-smith] partial: Cart scenarios reworked to measure at the rail block with a player tp; spawn_nbt removed (the attachment is not in entity NBT). Run icw2 on the existing build: persistence and block-function pass, placement, item use, placed-on-rail and flint still fail, with causes below.
Files: mods/icbm/gen_contracts_carriers.py, mods/icbm/hooks/src/glue/minecart.rs, planning/mods/icbm.contract/*_minecart.json (written by the generator, 47 files in all)
{"tests": "scenarios reworked for condensed_minecart: rail placement (ctl count at the rail block, displayed block, item used up), block function (powered rail, fuse, cart gone), flint (prime then blast), persistence (reload_chunk, cart and displayed block still there), dispenser (cart on the rail in front). 0 unit tests added; the scenario files are the tests.", "e2e": "run icw2 (run icw1 log file tmp/qa/run_icw1.log was never written; stdout kept in tmp/qa/run_icw2.out, game log in target/e2e-report/part_icw2/latest.log): 284 actions, 109 errors = 104 game-log recipe warnings plus 5 scenario failures. Passing: block function, persistence. Failing: placement, item use, placed-on-rail (all expect_item ==0 got 1: the held cart is not used up), interaction (interact_entity finds no minecart within 8 blocks, so the flint never primes and the zero check fails).", "fixes_made": "Player moved to [1,1,3] (2 blocks south of the rail) before use; cart counted with execute positioned at the rail block, distance ..2; leftover minecarts killed at the start of each scenario; spawn_nbt deleted and summon passes Compound::default(). Reason: attachments are saved in the separate store (horizon save.rs save_attachments), not into entity NBT, so haoMa/yinXin/isPrimed were never read or updated.", "clippy": "cargo clippy --all-targets -D warnings on mods/icbm/hooks: clean.", "untested": ["break unprimed cart drops the item: no break/attack step written for the cart yet (title still names it)", "sprite and max stack 1: no step reads it (generator note)", "ban region and kept quirks: need a ban region (not loadable yet)", "payload of the missile slice: not in carriers", "crafted recipe: contract-check compares it"], "not_read": "saw nothing of the other writer's folder; did not read rustyrails break/attack examples (grep returned none); horizon read only the attachment save path"}
