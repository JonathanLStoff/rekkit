---
created: 2026-12-31
updated: 2026-12-31
type: task
status: done
priority: normal
epic: mystcraft-1-spec
labels:
- key:other_a-contracts-commands-a-b
- mod:mystcraft
- role:test-smith
- step:1
- ticket
closed: 2026-12-31
closed_by: conductor
---

# mystcraft: Contracts B: Admin commands: agebook, create, permissions, meteor, time, downfall

Write the second, independent contract of each pair for the same features, from the part spec alone and without copying the -a ticket. Behaviours: cmd_agebook (Command myst-agebook: descriptive book for a Mystcraft dimension): L3: gives the player a Descriptive Book for the given or current dimension | L4: refuses non-Mystcraft dimensions; cmd_create_dim (Command myst-create: create a Mystcraft age): L3: creates the age for the given dimension number | L4: reports an error when the argument is missing; cmd_permissions (Command myst-permissions: link permissions per player): L3: lists and sets link permissions by player name | L3: tab-completes online players; cmd_spawn_meteor (Command myst-spawnmeteor: meteor above the player): L3: spawns a meteor 500 blocks above the player's X and Z, moving down | L4: players only; reports the spawn position; cmd_time (Command time: set or add time per dimension): L3: sets or adds to the time of a dimension | L3: tab-completes the verbs; cmd_toggle_downfall (Command toggledownfall: rain on or off per dimension): L3: toggles rain in the given or current dimension. Done: each file exists and make contract-check passes for it.

Size: ~60k tokens.
Covers: cmd_agebook, cmd_create_dim, cmd_permissions, cmd_spawn_meteor, cmd_time, cmd_toggle_downfall
Read first: spec Commands
Files: planning/mods/mystcraft.contract_b/cmd_agebook.json, planning/mods/mystcraft.contract_b/cmd_create_dim.json, planning/mods/mystcraft.contract_b/cmd_permissions.json, planning/mods/mystcraft.contract_b/cmd_spawn_meteor.json, planning/mods/mystcraft.contract_b/cmd_time.json, planning/mods/mystcraft.contract_b/cmd_toggle_downfall.json

## Resolution

### 2026-12-31T20:44:31Z · @conductor

Every contract file named here exists with scenarios, and make contract-check MOD=mystcraft reports 0 problems. The scenarios are played in the harness step.
