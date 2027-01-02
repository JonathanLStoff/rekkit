---
created: 2026-11-12
updated: 2026-11-12
type: bug
status: fixed
priority: normal
labels:
- content-author
- contract
- mod
- mod:rustpower_2
- needs:rekkit_core
- path:mods/rustpower_2
- step:3
- tier:Hard
- wave:1
beads_id: rk-nwb6
epic: redpower-2-3-2
closed: 2026-11-12
---

# rustpower_2: match the original: thermopile,voltmeter (content-author)

Differs from the original (scenario), for content-author:
- scenario 'thermopile generates blutricity between lava and water' has no test level ("level": 1-6: 1 placement & hitbox, 2 item use, 3 block function (energy, fuel, storage, GUI slots), 4 interaction with other blocks, 5 persistence (chunk reloaded from disk), 6 automation & sides (hoppers, tubes, sided access))

Recheck: make contract-check MOD=rustpower_2

## Beads import

- Beads id: `rk-nwb6`
- Beads status: `closed`
- Beads priority: `2`
- Beads type: `bug`
- Created (Beads): 2026-11-02T15:41:20Z
- Closed (Beads): 2026-11-03T03:28:23Z
- Close reason (Beads): No difference from the original any more (make contract-check)
