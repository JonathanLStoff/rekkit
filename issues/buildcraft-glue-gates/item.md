---
created: 2026-12-24
updated: 2026-12-24
type: task
status: done
priority: normal
epic: buildcraft-3-code
labels:
- key:part06-glue-gates
- mod:buildrust
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@buildcraft-gate-logic', '@buildcraft-pipe-wire', '@buildcraft-glue-wires']
closed: 2026-12-24
---

# buildrust: Glue: gates on pipes, triggers and actions

Engine glue for gates: a gate item on a pipe face (not on a gate interface), redstone triggers from the engine, the gate's action output to the pipe, the autarchic pulse into the power store, stub render position per side. Namespace check first. Done: contract-check OWNER=hook-engineer clean for the 14 gate ids; their level 3 scenarios for AND, OR and the pulse pass.

Size: ~150k tokens.
Covers: pipe_gate, pipe_gate_iron_and, pipe_gate_iron_or, pipe_gate_gold_and, pipe_gate_gold_or, pipe_gate_diamond_and, pipe_gate_diamond_or, pipe_gate_autarchic, pipe_gate_autarchic_iron_and, pipe_gate_autarchic_iron_or, pipe_gate_autarchic_gold_and, pipe_gate_autarchic_gold_or, pipe_gate_autarchic_diamond_and, pipe_gate_autarchic_diamond_or
Read first: spec 2.3 Pipe Gates & Logic, 6.2 Items
Java: BlockGenericPipe:315-402, GateVanilla:22-27
Files: mods/buildrust/hooks/src/glue/pipe_gates.rs

## Comments

### 2026-12-24T23:33:46Z · @conductor

Done in the working tree 2026-12-24: gate green and contract-check clean. Its live scenario has not run (Minecraft 26.4.1 is not on this PC).
