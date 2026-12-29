---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: gravity-gun-2-2
labels:
- key:other-test-sounds
- mod:gravrust_gun
- role:test-smith
- step:2
- ticket
closed: 2026-12-28
closed_by: conductor
---

# gravrust_gun: Contract for sounds (contract)

Write planning/mods/gravrust_gun.contract/sounds.json for the feature sounds, level 2: pickup on a pick up, drop on letting go with the use key, fire on every launch with or without a target, equip when a gun is selected, nothing on a failed pick up and nothing when the gun is put away while holding. Read what was played with whatever horizon-ctl reports of sounds; if it reports none, let the scenario do the actions and fail on any error in the log about a missing sound, and report that as a follow_up. The gun is gravrust_gun:gravrust_gun or gravrust_gun:supercharged_gravity_gun, held; use (right mouse) and attack (left mouse) through the `key` step, aimed with `look`. /kill and /tp do nothing to gravrust_gun:block: let it land. Done: the file parses and the attribute is in a scenario's covers.

Size: ~50k tokens.
Covers: sounds
Read first: spec 2.17 Sounds, Sound files
Java: SoundHandler#onSoundLoad
Files: planning/mods/gravrust_gun.contract/sounds.json

## Comments

### 2026-12-28T16:06:13Z · @test-smith

[test-smith] done: sounds.json written: 5 level 2 scenarios that play every sound moment, but none can hear a sound; e2e dry run fails because the gun items are not built yet.
Files: planning/mods/gravrust_gun.contract/sounds.json
STATUS: done
TESTS: 5 scenarios added, none played live (no port yet). cargo test: pass (1 existing test).
E2E: dry-run FAIL, before reaching the scenarios: data/gravrust_gun/horizon/creative_tab/gravrust_gun.json names gravrust_gun:gravrust_gun, which is not an item of the mod yet. So the dry run has not validated sounds.json. contract-check: 2 problems, both the unbuilt gun items, none about sounds. e2e-gen: nothing new.
UNTESTED: that a sound is actually heard, its volume 0.3 and pitch 1, and that a failed pick up and putting the gun away are silent. The scenarios assert the actions (block held, dropped, launched, bedrock left alone) and otherwise rely on the session failing on ERROR/FATAL/panic log lines. A port that plays no sound at all would pass, although the attribute is in covers as the ticket asks. The click with no target at all has no visible result to assert. Each scenario's text lists the sounds expected in order, for a listener or a later check.
Whether horizon-ctl reports sounds: not confirmed. horizon-ctl --help needed an approval I did not have, and a search of horizon/ in this worktree returned nothing even for 'horizon-ctl', so its source is probably not checked out here. planning/harness.md and the other contracts show no such command.
Input: used the ctl mouse left/right down/up steps, as gravrust_gun.json does, not the key step the ticket names. The gun is put away and taken out with /item replace, not by a hotbar key.
Java: equip sounds once the slot switch has finished (TickHandlerClient 140-175), also when going from one gun to the other in another slot.
Did not open or see gravrust_gun.contract_b.

## Resolution

### 2026-12-28T16:06:13Z · @conductor

sounds.json written: 5 level 2 scenarios that play every sound moment, but none can hear a sound; e2e dry run fails because the gun items are not built yet.
