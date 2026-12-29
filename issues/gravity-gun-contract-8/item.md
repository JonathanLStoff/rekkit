---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: gravity-gun-2-2
labels:
- key:other-test-b-sounds
- mod:gravrust_gun
- role:test-smith
- step:2
- ticket
closed: 2026-12-28
closed_by: conductor
---

# gravrust_gun: Contract for sounds (contract_b)

Write planning/mods/gravrust_gun.contract_b/sounds.json for the feature sounds, level 2: pickup on a pick up, drop on letting go with the use key, fire on every launch with or without a target, equip when a gun is selected, nothing on a failed pick up and nothing when the gun is put away while holding. Read what was played with whatever horizon-ctl reports of sounds; if it reports none, let the scenario do the actions and fail on any error in the log about a missing sound, and report that as a follow_up. The gun is gravrust_gun:gravrust_gun or gravrust_gun:supercharged_gravity_gun, held; use (right mouse) and attack (left mouse) through the `key` step, aimed with `look`. /kill and /tp do nothing to gravrust_gun:block: let it land. Done: the file parses and the attribute is in a scenario's covers.

Size: ~50k tokens.
Covers: sounds
Read first: spec 2.17 Sounds, Sound files
Java: SoundHandler#onSoundLoad
Files: planning/mods/gravrust_gun.contract_b/sounds.json

## Comments

### 2026-12-28T16:08:02Z · @test-smith

[test-smith] done: sounds.json (contract_b) written: 8 scenarios, 4 per gun, all covering the sounds attribute. They play the moments but cannot hear the sounds; none has been played in a game; the e2e dry run fails on the creative tab, outside this ticket.
Files: planning/mods/gravrust_gun.contract_b/sounds.json
STATUS: done
TESTS: 8 scenarios added, not played live (the guns are not built yet) and never seen failing. The file parses. cargo test passes (1 existing test).
E2E: dry-run FAIL: 'data/gravrust_gun/horizon/creative_tab/gravrust_gun.json: gravrust_gun:gravrust_gun is not one of this mod's items or block items'. The run stopped there, so it is not known whether it would accept these scenarios. e2e-gen added nothing.
SCENARIOS, per gun: taken out, lifts, drops, lifts again and launches; fires at the sky and at a stone it does not hold; fails on bedrock and on the sky, then lifts a stone with the same click (shows the clicks arrive); put away while holding, taken out again.
UNTESTED: whether pickup, drop, fire and equip are really heard, their volume 0.3 and pitch 1, that equip is heard by the local player only, and that a failed pick up and putting the gun away are silent. The scenarios assert only the world's state at each moment, so a port that plays no sound at all would pass. I found no sound report: none in planning/harness.md, no sound step in the other contracts searched, and the harness runs with HORIZON_NO_AUDIO=1. Not confirmed from horizon-ctl itself: its --help needed an approval I did not have, and a search of horizon/ for 'horizon-ctl' matched nothing in this worktree. By harness.md a session fails on ERROR/FATAL/panic lines; whether a missing sound logs at that level is not known.
CLICKS: they use the ctl step 'mouse right|left click', as gravrust_gun.json in contract_b does, not the 'key' step the ticket names.
OTHER FOLDER: I did not open gravrust_gun.contract/, but the brief printed the names of its 5 sounds scenarios, so I saw those before writing mine.

### 2026-12-28T16:08:02Z · @conductor

Report filed, status not changed to done: For more information, try '--help'.. Redo this work when the issue is ready (make fleet-ready).

## Resolution

### 2026-12-28T16:12:25Z · @conductor

Done: contract_b sounds.json, 8 scenarios. Closed by hand: the filing failed on trailing space (fixed).
