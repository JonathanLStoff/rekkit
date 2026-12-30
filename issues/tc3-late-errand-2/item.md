---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: high
epic: thaumcraft-3
labels:
- step:4
- mod:thaumrust_3
- role:hook-engineer
- ticket
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: write the mirror errands with the world's saves, not at each crossing

# thaumrust_3: write the mirror errands with the world's saves, not at each crossing

tc3-late-errand made the errands safe over a server stop, but the file is written with an fsync at the end of `errands::tick` for each crossing, on the tick thread: a mirror fed by a hopper or a farm
would write to the disk every tick. Write it when the world saves instead: a new `magic_mirror_errands::save(host)` (FILE.keep) called from `world_save_start` and `level_save` in hooks/src/lib.rs, and no
FILE.keep in the tick. A clean stop must still write the last state (after the last crossing). Regions save after world_save_start in an autosave: check that case in the code.

Acceptance
- [ ] No file is written in a tick without a save; the test of push, stop, start still passes.
- [ ] make agent-gate MOD=thaumrust_3 passes.

owns: mods/thaumrust_3/hooks/src/lib.rs, mods/thaumrust_3/hooks/src/glue/blocks/magic_mirror_errands.rs, mods/thaumrust_3/hooks/src/glue/blocks/removed.rs, mods/thaumrust_3/src/magic_mirror, mods/thaumrust_3/hooks/tests

## Comments

### 2026-12-29T08:02:33Z · @hook-engineer

[hook-engineer] done: The mirror errands are written at world_save_start and level_save, no longer at each crossing; only regions still write in a tick, for 5 s after a save.
Files: mods/thaumrust_3/hooks/src/lib.rs, mods/thaumrust_3/hooks/src/glue/blocks/magic_mirror_errands.rs, mods/thaumrust_3/hooks/src/glue/blocks/magic_mirror_errands_file.rs
STATUS: done
HOOKS: world_save_start, level_save -> magic_mirror_errands::save -> writes mirror_errands.json if it changed. level_tick_post -> magic_mirror_errands::tick -> no write, except the region case below.
REGIONS (read in the engine's code, not played in a game): in an autosave the server fires both hooks, then asks the regions; each writes its chunks at the end of its next tick, after level_tick_post, and no hook fires there. A crossing in between would be in neither save after a crash. So for 5 s after a save (REGIONS_SAVE), a tick of a region (not of the server's own part) writes the file if it changed. This departs from the ticket's 'no FILE.keep in the tick'. A busy mirror in a region can write each tick in those 5 s.
LIMITS: 5 s is a chosen bound; a region that saves later than that is not covered. After a crash, a stack that crossed between two parts saved at different moments can still be lost or doubled, as the parts are not saved at one moment.
CLEAN STOP: from the engine's code, regions stop first, then the final save fires world_save_start after the last tick, so the last state is written.
TESTS: 23 errand tests pass, 2 new: 20 ticks with crossings write nothing and two saves write once; the region window opens and closes. The push, stop, start test now saves at the stop, as the server does. The region write in tick() itself has no test.
magic_mirror_errands_file.rs is not named in the ticket's owns list, but File lives there. removed.rs and src/magic_mirror needed no change.
GAPS: the horizon follow_up.
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass; cargo fmt --check clean

## Resolution

### 2026-12-29T08:02:34Z · @conductor

The mirror errands are written at world_save_start and level_save, no longer at each crossing; only regions still write in a tick, for 5 s after a save.
