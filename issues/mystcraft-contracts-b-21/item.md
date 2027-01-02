---
created: 2026-12-31
updated: 2026-12-31
type: task
status: done
priority: normal
epic: mystcraft-1-spec
labels:
- key:other_a-contracts-commands-b-b
- mod:mystcraft
- role:test-smith
- step:1
- ticket
closed: 2026-12-31
---

# mystcraft: Contracts B: Admin commands: instability and tpx

Write the second, independent contract of each pair for the same features, from the part spec alone and without copying the -a ticket. Behaviours: cmd_toggle_instability (Command myst-toggleworldinstability: age instability on or off): L3: toggles the instability flag of a Mystcraft age, or sets it from a true or false argument | L4: non-players must give a dimension; refuses non-Mystcraft dimensions; cmd_tpx (Command tpx: teleport to a link target): L3: teleports the sender to a named link target | L4: operators may use the operator path; other players are checked against the link. Done: each file exists and make contract-check passes for it.

Size: ~60k tokens.
Covers: cmd_toggle_instability, cmd_tpx
Read first: spec Commands
Files: planning/mods/mystcraft.contract_b/cmd_toggle_instability.json, planning/mods/mystcraft.contract_b/cmd_tpx.json

## Resolution

### 2026-12-31T18:04:22Z · @issuectl

Contract written; its scenarios passed in game on build 12 (parts mystB12h1 and mystB12h2, 12-31).
