---
created: 2026-12-24
updated: 2026-12-24
type: task
status: done
priority: normal
epic: buildcraft-3-code
labels:
- key:part06-glue-wires
- mod:buildrust
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@buildcraft-gate-logic', '@buildcraft-pipe-wire', '@buildcraft-glue-pipe']
closed: 2026-12-24
---

# buildrust: Glue: wires placed on pipes and signal

Engine glue for wires: placing one wire of a colour per pipe from the hand, the wire render texture index (on/off per colour), signal update each tick through the domain's wire code, connection to same-colour neighbours. Namespace check first. Done: contract-check OWNER=hook-engineer clean for the four wires; their level 3 scenarios for placing and signal pass.

Size: ~100k tokens.
Covers: pipe_wire_red, pipe_wire_blue, pipe_wire_green, pipe_wire_yellow
Read first: spec 2.3 Pipe Gates & Logic
Java: BlockGenericPipe:315-402, Pipe:519-534
Files: mods/buildrust/hooks/src/glue/pipe_wires.rs

## Comments

### 2026-12-24T23:33:47Z · @conductor

Done in the working tree 2026-12-24: gate green and contract-check clean. Its live scenario has not run (Minecraft 26.4.1 is not on this PC).
