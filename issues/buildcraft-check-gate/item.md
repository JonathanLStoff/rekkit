---
created: 2026-12-24
updated: 2026-12-24
type: bug
status: fixed
priority: normal
epic: buildcraft-3-code
closed: 2026-12-24
---

# buildrust: check the gate item ids beyond pipe_gate and pipe_gate_autarchic against the port's contracts

Gate::item_id uses names like pipe_gate_iron_and and pipe_gate_autarchic_gold_or that I chose; the Java only registers pipeGate and pipeGateAutarchic. A mismatch would break the contract's item ids.

## Comments

### 2026-12-24T23:33:45Z · @conductor

Done in the working tree 2026-12-24: gate green and contract-check clean. Its live scenario has not run (Minecraft 26.4.1 is not on this PC).
