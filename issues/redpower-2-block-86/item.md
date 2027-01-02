---
created: 2026-11-12
updated: 2026-11-12
type: feature
status: done
priority: normal
labels:
- block
- mod
- mod:rustpower_2
- needs:rekkit_core
- path:mods/rustpower_2
- step:3
- tier:Hard
- wave:1
beads_id: rk-qst.3.38
epic: redpower-2-3-2
closed: 2026-11-12
---

# rustpower_2: block synchronizer

Differs from the original (attribute, facing, shape, texture), for content-author:
- level 4 (interaction with other blocks): attribute 'latches two input pulses and emits joint output pulse only when both have arrived' has no scenario testing it (a level-4 scenario with "covers": ['latches two input pulses and emits joint output pulse only when both have arrived'] in planning/mods/rustpower_2.contract/synchronizer.json)
- face up is vanilla's minecraft:block/comparator; the original is sprite 160 of eloraam/logic/logic1.png
- face down is vanilla's minecraft:block/comparator; the original is sprite 0 of eloraam/logic/logic1.png
- face north is vanilla's minecraft:block/comparator; the original is sprite 0 of eloraam/logic/logic1.png
- face east is vanilla's minecraft:block/comparator; the original is sprite 0 of eloraam/logic/logic1.png
- face south is vanilla's minecraft:block/comparator; the original is sprite 0 of eloraam/logic/logic1.png
- face west is vanilla's minecraft:block/comparator; the original is sprite 0 of eloraam/logic/logic1.png
- the original's shape is [0, 0, 0, 16, 2, 16]; the model is a full cube
- the original turns to face the player; the blockstate does not turn the model (facing=... variants with y/x)

Recheck: make contract-check MOD=rustpower_2

## Beads import

- Beads id: `rk-qst.3.38`
- Beads status: `closed`
- Beads priority: `2`
- Beads type: `feature`
- Created (Beads): 2026-11-01T19:59:09Z
- Closed (Beads): 2026-11-08T14:34:17Z
- Close reason (Beads): Closed

## Comments

### 2026-11-12T16:48:12Z · @beads-import

[2026-11-08T14:25:21Z · unknown] [content-author] complete: Verified content JSON, textures, models, and contract matching for rk-qst.3.38
