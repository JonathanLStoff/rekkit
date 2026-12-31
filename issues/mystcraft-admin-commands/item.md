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
blocked_by: ['@mystcraft-contracts-admin', '@mystcraft-contracts-b-20']
---

# mystcraft: Admin commands A: agebook, create, permissions, meteor, time, downfall

Register the six server commands agebook, create, permissions, meteor, time and downfall under their names, with the argument and error behaviour in each feature. Done: each command's level 3 scenario runs as operator and each error path returns its message.

Size: ~110k tokens.
Covers: cmd_agebook, cmd_create_dim, cmd_permissions, cmd_spawn_meteor, cmd_time, cmd_toggle_downfall
Read first: spec Commands
Java: CommandCreateAgebook#b, CommandCreateDim#b, CommandMystPermissions#b, CommandSpawnMeteor#b, CommandTime#b, CommandToggleDownfall#b
Files: mods/mystcraft/src/commands/mod.rs
