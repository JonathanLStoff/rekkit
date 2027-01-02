---
created: 2026-11-12
updated: 2026-11-12
type: bug
status: fixed
priority: normal
labels:
- core
- for:rustpower_2
- mod
- mod:rustpower_2
- needs:rekkit_core
- path:mods/rustpower_2
- step:3
- tier:Hard
- wave:1
beads_id: rk-qst.3.214
epic: rekkit-core-3
closed: 2026-11-12
---

# rekkit_core: update GridNode::restrictor_weight to 1,000,000

rekkit_core currently uses 500 for restrictor tube weight whereas RustPower 2 pneumatic tube routing uses 1,000,000.

## Beads import

- Beads id: `rk-qst.3.214`
- Beads status: `closed`
- Beads priority: `2`
- Beads type: `bug`
- Created (Beads): 2026-11-01T20:32:17Z
- Closed (Beads): 2026-11-01T21:32:40Z
- Close reason (Beads): Implemented locally in rustpower_2; core enhancement filed
