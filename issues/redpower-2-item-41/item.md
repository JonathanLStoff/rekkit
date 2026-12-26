---
created: 2026-11-12
updated: 2026-11-12
type: feature
status: done
priority: normal
labels:
- item
- mod
- mod:rustpower_2
- needs:rekkit_core
- path:mods/rustpower_2
- step:3
- tier:Hard
- wave:1
beads_id: rk-qst.3.173
epic: redpower-2-3-2
closed: 2026-11-12
---

# rustpower_2: item green_sapphire_handsaw

Differs from the original (attribute, item, level), for content-author:
- level 2 (item use): attribute 'cuts solid blocks into covers and panels in crafting grid losing durability' has no scenario testing it (a level-2 scenario with "covers": ['cuts solid blocks into covers and panels in crafting grid losing durability'] in planning/mods/rustpower_2.contract/green_sapphire_handsaw.json)
- needs a level-2 scenario (item use)
- durability 640 in the original; minecraft:max_damage is None

Recheck: make contract-check MOD=rustpower_2

## Beads import

- Beads id: `rk-qst.3.173`
- Beads status: `closed`
- Beads priority: `2`
- Beads type: `feature`
- Created (Beads): 2026-11-01T20:01:25Z
- Closed (Beads): 2026-11-03T03:47:44Z
- Close reason (Beads): Matches the original: make contract-check and the last harness run find no difference
