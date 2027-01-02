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

# thaumrust_3: a stack on its way through a mirror must survive a server stop

# thaumrust_3: a stack on its way through a mirror must survive a server stop

An errand is held in memory (Removed::push) and copied to the target level's saved data only in that level's own tick (Removed::ready), so a stack sent in the server's last tick is gone from
the sender's world and saved nowhere (server_stopped clears the list). Keep it: save it with the sender's level at the moment it is pushed and take it out once the target has it, or give the
errands a last pass when the server is stopping. No stack may be there twice after a crash between the two either if that is avoidable; losing none comes first.

Acceptance
- [ ] A test: push, stop, start, the stack arrives once.
- [ ] Each change has a unit or hook test; the contract scenarios named or needed are written or corrected in planning/mods/thaumrust_3.contract/<name>.json.
- [ ] make agent-gate MOD=thaumrust_3 passes.

owns: mods/thaumrust_3/hooks/src/glue/blocks, mods/thaumrust_3/src/magic_mirror, mods/thaumrust_3/hooks/tests

## Comments

### 2026-12-29T07:36:59Z · @hook-engineer

[hook-engineer] done: The mirrors' errands of all levels are kept in one file of the world (horizon-mod-data/thaumrust_3/mirror_errands.json), rewritten at the end of each level or region tick that changed them, so a stack sent in the server's last tick arrives once after a restart. A crash that falls while a stack is in flight can still lose or double it: see the first follow_up.
Files: mods/thaumrust_3/hooks/src/glue/blocks/magic_mirror_errands_file.rs, mods/thaumrust_3/hooks/src/glue/blocks/magic_mirror_errands.rs, mods/thaumrust_3/hooks/src/glue/blocks/magic_mirror.rs, mods/thaumrust_3/hooks/src/glue/blocks/removed.rs, mods/thaumrust_3/hooks/src/glue/blocks/held.rs, mods/thaumrust_3/hooks/src/glue/blocks/mod.rs
STATUS: done. HOOKS: level_tick_post (existing wiring, lib.rs unchanged) -> magic_mirror_errands::tick -> restores the file once per run of the server, does the errands, writes the file if the list changed; server_stopped (existing) -> forgets it for the next world. WHY A FILE: a mod can write only the attachments of the host's own level, and a region has none, so neither the sender's nor the target's level data covers all cases. The old attachment thaumrust_3:mirror_errands is only read now, emptied and moved to the file (existing worlds). TESTS: push, stop, start, arrives once (a_stack_sent_in_the_last_tick_arrives_once_after_a_restart); other world, damaged file, file that cannot be opened for a while, hand mirror question not kept, take-over of the old copies. These are unit tests against a fake folder: a stop and start in the running game was not played. No contract file was changed: I found no scenario in thaumrust_3.contract that restarts the server. LIMITS: (1) crash, not clean stop: the file is written per tick, the chunks per autosave. A stack in flight during an autosave and delivered after it is lost if the server crashes before the next save; one sent after the last autosave is doubled if the crash comes before it is delivered. (2) each write is an fsync on the tick thread, up to two per crossing; its cost was not measured. GAPS: none in horizon (world_save_start and level_save exist). CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass; cargo test errand 24 passed.

## Resolution

### 2026-12-29T07:36:59Z · @conductor

The mirrors' errands of all levels are kept in one file of the world (horizon-mod-data/thaumrust_3/mirror_errands.json), rewritten at the end of each level or region tick that changed them, so a stac
