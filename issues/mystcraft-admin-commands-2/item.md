---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: mystcraft-3-code
labels:
- key:other_a-commands-b
- mod:mystcraft
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@mystcraft-contracts-admin-2', '@mystcraft-contracts-b-21', '@mystcraft-admin-commands']
---

# mystcraft: Admin commands B: instability and tpx

Register the two server commands myst-toggleworldinstability and tpx under their names, with the argument and error behaviour in each feature. Done: the level 3 scenarios pass as operator and the non-player and non-Mystcraft error paths return their messages.

Size: ~50k tokens.
Covers: cmd_toggle_instability, cmd_tpx
Read first: spec Commands
Java: CommandToggleWorldInstability#b, CommandTPX#b
Files: mods/mystcraft/src/commands/mod.rs
