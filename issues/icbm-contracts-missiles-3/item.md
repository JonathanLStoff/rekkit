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

# rustbm: Contracts of missiles, open attributes

## Description

## Comments

### 2026-12-28T10:56:33Z · @test-smith

[test-smith] partial: Missile contracts regenerated from one generator with per-family scenarios; contract-check problems on the 27 missile ids fell from 265 to 172. Blast and landing could not be tested with the steps available.
Files: mods/icbm/gen_contracts_missiles.py, planning/mods/icbm.contract/condensed_missile.json (and the other 21 kind *_missile.json), planning/mods/icbm.contract/anti_ballistic_missile.json, cluster_missile.json, nuclear_cluster_missile.json, homing_missile.json, missile_module.json
{"did_not_see_other_writer": true, "problems_before": 265, "problems_after": 172, "counting": "lines of target/fleet/progress/icbm-missiles-cc.txt for the 27 ids (22 kinds, 4 specials, missile_module); before counted from tmp/qa/icbm_cc.txt", "covered_per_kind": "fired by the hand-held launcher (L2 fired by + right click launches), refused for meta 13+ and specials (L2 not fired / does not fire specials), saved item id through a platform reload (L5), a fired missile still flying after reload_chunk (no covers, L3 flight), missile_module use does nothing (L2)", "open_with_reason": {"L1 item line (item id, meta, ItemID, base texture)": "no step reads the item model or sprite", "L1 item stack 1, meta = kind id, icon 32, creative tab": "max stack needs a readback of one slot; no verified hotbar slot number", "L1 drawn as the kind model / specialModels": "model and texture: only expect_photo could show it, not used", "L3 flies as DaoDan and explodes through ZhaPin kind": "the explosion needs a landing 40 blocks from the origin; steps only offset from the origin, so no absolute target can be set. Flight alone is covered only without covers", "L4 shapeless missile_module + explosives (recipe)": "contract-check compares recipes with the recipe files; no craft step in scenario-steps", "L4 homing: tracker (ItGenZongQi) sets target": "tracker item id not in the features; no step can give it", "L5 missile_module meta saved with the item stack": "no platform slot takes a module; no step saves it", "L3 missile_module: no flight, consumed by recipe": "a recipe effect; no step", "outline: banned spot drops it back as this item": "no step sets a ban flag (spec-writer level: no test level)", "outline: homing attribute 'name unsure', 'id is a guess' lines": "spec facts marked unsure in the features; not guessed in the contract"}, "facts_missing": ["fuse and blast radius per kind for the blast test: blasts_basic gives condensed radius 2.0 and breaching 6.0 in ZhaPin terms, but the landing and the damage check need the absolute target", "launch from a platform or cruise launcher: inaccuracy 30 on x and z (platform) makes a 40-block target miss; cruise launch has no inaccuracy but needs an absolute target coordinate"], "lint": "python scripts/qa/lint_scenarios.py rustbm: 39 messages on my files, all 'give rustbm:<item>[custom_data={joules:...}]' reported as unknown: known() in lint_scenarios.py splits on ':' and keeps the component suffix, so it is a linter false positive; the same give form is the documented one in scenario-steps and the brief", "dry_run": "not run: the game is not started and no e2e run was asked for", "removed_from_generator": "entity files (missile, fragment, flying_block, light_beam) and rocket_launcher.json are no longer written by this generator; the files already on disk are not mine to delete and their owner must check them"}
