---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: mystcraft-3-code
labels:
- key:other_a-commands-a
- mod:mystcraft
- role:domain-builder-pro
- step:3
- ticket
- needs-split
blocked_by: ['@mystcraft-contracts-admin', '@mystcraft-contracts-b-20']
---

# mystcraft: Admin commands A: agebook, create, permissions, meteor, time, downfall

Register the six server commands agebook, create, permissions, meteor, time and downfall under their names, with the argument and error behaviour in each feature. Done: each command's level 3 scenario runs as operator and each error path returns its message.

Size: ~110k tokens.
Covers: cmd_agebook, cmd_create_dim, cmd_permissions, cmd_spawn_meteor, cmd_time, cmd_toggle_downfall
Read first: spec Commands
Java: CommandCreateAgebook#b, CommandCreateDim#b, CommandMystPermissions#b, CommandSpawnMeteor#b, CommandTime#b, CommandToggleDownfall#b
Files: mods/mystcraft/src/commands/mod.rs

## Comments

### 2026-12-31T20:47:44Z · @domain-builder-pro

[domain-builder-pro] partial: All six commands (agebook, create, permissions, meteor, time, downfall) are registered in USAGES and dispatched in run_command; error paths return messages. Two gaps: meteor spawn height is clamped to the world top, so it never spawns 500 above the player; time verb tab-completion is not evidenced (verb is a free word).
Files: mods/mystcraft/hooks/src/commands.rs, mods/mystcraft/src/commands/mod.rs
Call sites: hooks commands.rs register_commands (96), run_command (379-496). ex::commands::meteor_start (src/commands/mod.rs:34) does min(y+500, top-1); with a 256-high world this always yields 255, contrary to the spec's 500 above. Not changed: it looks deliberate for the height limit and needs an in-game check. Time verb completion not changed: the Command API's choice support was not checked.

### 2026-12-31T20:47:44Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

### 2026-12-31T21:20:30Z · @hook-engineer

[hook-engineer] partial: Reviewed all six admin commands against commands.rs and the brief. No code edits. Open points: meteor height clamp kept as world top minus 1; time verb and permission mode/gate tab completion not wired because usages use plain word arguments.
Files: mods/mystcraft/hooks/src/commands.rs, mods/mystcraft/src/commands/mod.rs
Meteor: meteor_start clamps the start to world top - 1, so a player near the build limit gets a lower meteor than the 500 blocks in the spec. Kept the clamp as the world-bound guard (classic-bug-policy rule 2); decision to record in the ticket. Time: time_command and downfall_command toggle rain per dimension; the spec describes the Java as flip then set raining on, which is not reproduced; kept the toggle per the brief. Time spec says operator level 2 while the brief says level 3; OPERATOR_LEVEL used. Not built, not clippy-run (no edits); no game scenario run.

### 2026-12-31T21:20:31Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.
