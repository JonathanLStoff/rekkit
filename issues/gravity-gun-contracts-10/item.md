---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: gravity-gun-2-2
labels:
- key:other-test-b-rules
- mod:gravrust_gun
- role:test-smith
- step:2
- ticket
closed: 2026-12-28
closed_by: conductor
---

# gravrust_gun: Contracts (contract_b): settings, forbidden tag, dimensions, Christmas

Write planning/mods/gravrust_gun.contract_b/<name>.json for settings, grab_blacklist_tag, dimension_and_logout, christmas_spiders: a scenario at its level for every attribute, expectations from the Java. settings: the defaults are tested by what the gun does without any file. Changing a setting needs its file in config/, and the forbidden tag needs a data pack: the harness has no step for either, so write the scenarios as they should run, and report the lack as a follow_up. dimension_and_logout: hold a mob, then a chest with items, and `execute in minecraft:the_nether run tp`; count the mob, the block entity and the items on both sides: once in all. christmas_spiders: on any other day a spider let go in the air does not turn; the day itself is proved by a unit test of the builder. The gun is gravrust_gun:gravrust_gun or gravrust_gun:supercharged_gravity_gun, held; use (right mouse) and attack (left mouse) through the `key` step, aimed with `look`. /kill and /tp do nothing to gravrust_gun:block: let it land. Done: the files parse and every attribute the outline gives these features is in some scenario's covers.

Size: ~140k tokens.
Covers: settings, grab_blacklist_tag, dimension_and_logout, christmas_spiders
Read first: spec Settings file, Blocks other mods forbid, Other dimensions, leaving, stopping, Christmas spiders
Java: CommonProxy#loadProperties, ConnectionHandler#onPlayerChangedDimension
Files: planning/mods/gravrust_gun.contract_b/settings.json, planning/mods/gravrust_gun.contract_b/grab_blacklist_tag.json, planning/mods/gravrust_gun.contract_b/dimension_and_logout.json, planning/mods/gravrust_gun.contract_b/christmas_spiders.json

## Comments

### 2026-12-28T16:14:43Z · @test-smith

[test-smith] done: Four contract_b files, 16 scenarios; every outlined attribute is in a covers. 10 scenarios wait for harness steps that do not exist (config, data pack, rejoin) and are skipped by name until then. None has been played: the gun is not built.
Files: planning/mods/gravrust_gun.contract_b/settings.json, planning/mods/gravrust_gun.contract_b/grab_blacklist_tag.json, planning/mods/gravrust_gun.contract_b/dimension_and_logout.json, planning/mods/gravrust_gun.contract_b/christmas_spiders.json
STATUS: done
TESTS: 16 scenarios added (settings 9, grab_blacklist_tag 2, dimension_and_logout 4, christmas_spiders 1), 0 played, none seen to fail yet. cargo test passes (1 existing test; none added).
E2E: dry-run FAIL, before it reaches any scenario: data/gravrust_gun/horizon/creative_tab/gravrust_gun.json names gravrust_gun:gravrust_gun, which is not an item of the mod yet. So the harness has not parsed these steps. A script of mine checked that the files parse, that covers and levels match the outline, that step kinds are known ones and that saved names exist. e2e-gen: nothing new.
GATED: 10 scenarios carry a made-up name in "with", so they should be skipped by name: harness_config_step (6 settings, 1 tag), harness_data_pack_step (2 tag, one of them also needs config), harness_rejoin_step (2 logout). Their ctl words are PROPOSALS, not existing horizon-ctl commands: [config, gravrust_gun, <table.key>, <value>], [config, gravrust_gun, --reset], [data-pack, block-tag, <tag>, <blocks...>] (replaces the tag's blocks; none empties it), [rejoin]. When the steps exist, adapt the words and remove the names from "with". A covers on a gated scenario is not proof: list and whitelist, the setting values, reload without restart, cannot_grab and logout are unproved until then.
UNTESTED: grabablePlayers (needs a second player; it is in the covers text of a combined attribute, but no scenario exercises it). The spin on 25 December itself (the builder's unit test, as the ticket says). Fuel, sound and model settings are not in this outline entry's attributes.
WEAK: christmas_spiders reads the entity's stored Rotation over 4 ticks, but the spec turns the spider with entity_set_rotation_for, which stores nothing, so a port that wrongly spins on other days would pass that check. The scenario also takes 5 photos per spider for a person to compare. It must not be played on 25 December.
CHOICES: mouse clicks use ctl mouse right/left, as the other contract_b files do, not the key step the ticket names. The dimension scenarios forceload both sides so that a copy left behind is counted, and also go back to the overworld. I did not open the other contract folder; one grep for gamerule used the glob *.contract/*.json over all mods and showed only buildrust and equivalent_rust_2 lines.

## Resolution

### 2026-12-28T16:14:44Z · @conductor

Four contract_b files, 16 scenarios; every outlined attribute is in a covers. 10 scenarios wait for harness steps that do not exist (config, data pack, rejoin) and are skipped by name until then. None
