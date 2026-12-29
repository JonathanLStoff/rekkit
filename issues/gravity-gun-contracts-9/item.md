---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: gravity-gun-2-2
labels:
- key:other-test-rules
- mod:gravrust_gun
- role:test-smith
- step:2
- ticket
closed: 2026-12-28
closed_by: conductor
---

# gravrust_gun: Contracts (contract): settings, forbidden tag, dimensions, Christmas

Write planning/mods/gravrust_gun.contract/<name>.json for settings, grab_blacklist_tag, dimension_and_logout, christmas_spiders: a scenario at its level for every attribute, expectations from the Java. settings: the defaults are tested by what the gun does without any file. Changing a setting needs its file in config/, and the forbidden tag needs a data pack: the harness has no step for either, so write the scenarios as they should run, and report the lack as a follow_up. dimension_and_logout: hold a mob, then a chest with items, and `execute in minecraft:the_nether run tp`; count the mob, the block entity and the items on both sides: once in all. christmas_spiders: on any other day a spider let go in the air does not turn; the day itself is proved by a unit test of the builder. The gun is gravrust_gun:gravrust_gun or gravrust_gun:supercharged_gravity_gun, held; use (right mouse) and attack (left mouse) through the `key` step, aimed with `look`. /kill and /tp do nothing to gravrust_gun:block: let it land. Done: the files parse and every attribute the outline gives these features is in some scenario's covers.

Size: ~140k tokens.
Covers: settings, grab_blacklist_tag, dimension_and_logout, christmas_spiders
Read first: spec Settings file, Blocks other mods forbid, Other dimensions, leaving, stopping, Christmas spiders
Java: CommonProxy#loadProperties, ConnectionHandler#onPlayerChangedDimension
Files: planning/mods/gravrust_gun.contract/settings.json, planning/mods/gravrust_gun.contract/grab_blacklist_tag.json, planning/mods/gravrust_gun.contract/dimension_and_logout.json, planning/mods/gravrust_gun.contract/christmas_spiders.json

## Comments

### 2026-12-28T16:41:56Z · @test-smith

[test-smith] done: Contracts for settings, grab_blacklist_tag, dimension_and_logout and christmas_spiders: 25 scenarios, every outlined attribute covered at its level. None has been played.
Files: planning/mods/gravrust_gun.contract/settings.json, planning/mods/gravrust_gun.contract/grab_blacklist_tag.json, planning/mods/gravrust_gun.contract/dimension_and_logout.json, planning/mods/gravrust_gun.contract/christmas_spiders.json
STATUS: done
TESTS: 25 scenarios added, written from the Java, never played (the mod has no code). cargo test passes (1 existing test). contract-check OWNER=test-smith passes; e2e-gen adds nothing.
E2E: dry-run FAIL, also before these files: creative_tab/gravrust_gun.json names gravrust_gun:gravrust_gun, not yet an item of the mod. So the dry run has not judged the new scenarios.
UNTESTED: spinning on 25 December itself (builder's unit test). The christmas_spiders scenario reads Rotation[0]: a port that turns only the body yaw would not show there; it also fails if played on 25 December.
Keys and steps the brief or the documented format do not have, to be read as intended until the harness has them: scenario key `settings` (as in fuel.json; {} = no files), step {"settings": {..}} (write the file while the game runs), scenario key `block_tags` (data pack), step {"second_player": name, "at": [..]}, step {"relog": true}.
From the spec's decisions, not the Java: a bad value gives the default (2.14), the whitelist also binds the pull (2.5, Q4), a changed file counts without a restart.

## Resolution

### 2026-12-28T16:41:57Z · @conductor

Contracts for settings, grab_blacklist_tag, dimension_and_logout and christmas_spiders: 25 scenarios, every outlined attribute covered at its level. None has been played.
