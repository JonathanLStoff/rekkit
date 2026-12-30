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

# rustbm: Contracts of turrets, railgun, platform and bullets, open attributes

## Description

## Comments

### 2026-12-28T11:45:40Z · @test-smith

[test-smith] partial: Rewrote the sentry generator: placeholders replaced, but the live run of gun_turret failed on test faults and the rest of the ids were not run; the edits for reach, night time and the Health regex were refused by the token budget and are not applied.
Files: mods/icbm/gen_contracts_sentry.py, planning/mods/icbm.contract/gun_turret.json, planning/mods/icbm.contract/railgun.json, planning/mods/icbm.contract/railgun_shape.json, planning/mods/icbm.contract/turret_platform.json, planning/mods/icbm.contract/bullet_shell.json, planning/mods/icbm.contract/bullet.json, planning/mods/icbm.contract/railgun_bullet.json, planning/mods/icbm.contract/antimatter_bullet.json, planning/mods/icbm.contract/turret_seat.json
TESTS: 0 added in cargo; 9+9+2+7+8 scenarios in the contract files. E2E: not run (make e2e-gen and e2e-mod not run: outside my files). Static: lint shows 0 placeholders for my ids; contract-check shows 43 attribute lines with no passing scenario (untested until the game runs) and the texture and shape lines of gun_turret and railgun. Live game: build 11, run 1 of gun_turret only: all 9 gun scenarios failed on test faults (player out of reach, zombies absent in daylight, Health regex vs the data reply). 'container is full' on insert in 3 scenarios is probably the same reach fault; not yet a mod verdict. Not run: railgun, railgun_shape, turret_platform, ammunition ids; no second run. Open on purpose (a clause the steps cannot check): gun targeting composite (90% hit, 15 range, Capacity, unauthorised players), sweep range and idle, railgun fire composite (2000 ray, explosion 5/5 and 8/10), antimatter explosives removal, railgun L4 rider and L1 needs air above, bedrock and protected places, platform screens, terminal destroy, energy over-voltage, six sides, OWNER level (Users ID format guessed as ID:4, unverified), bullet_shell 90% drop and stack attributes. Did not read the port's Rust: test-writer mode forbids it.
