---
created: 2026-12-31
updated: 2026-12-31
type: task
status: done
priority: normal
epic: mystcraft-3-code
labels:
- key:other_b2-contracts-sun-moon-rainbow-a
- mod:mystcraft
- role:test-smith
- step:3
- ticket
closed: 2026-12-31
closed_by: conductor
---

# mystcraft: Contracts A: sun, dark sun, moon, dark moon and rainbow symbols (first)

Write the first contract of each pair: sun_normal (rarity 0.92, period 24000 ticks x wavelength, square at height 100 with half size 30, position follows the smoothed curve of time over period), sun_dark (rarity 0.73, no sun drawn), moon_normal (rarity 0.93, half size 20, 8-phase index (t / P) mod 8 on a 4 by 2 atlas), moon_dark (rarity 0.78, no moon drawn), rainbow (rarity 0.73, pops the angle, its stored angle is the negated angle, two 50-strip arcs of radius 100 with hue 0 to 240 degrees and alpha 0.5). Done: each file exists and make contract-check passes for it.

Size: ~60k tokens.
Covers: sun_normal, sun_dark, moon_normal, moon_dark, rainbow
Read first: spec 2. Systems
Files: planning/mods/mystcraft.contract/sun_normal.json, planning/mods/mystcraft.contract/sun_dark.json, planning/mods/mystcraft.contract/moon_normal.json, planning/mods/mystcraft.contract/moon_dark.json, planning/mods/mystcraft.contract/rainbow.json

## Resolution

### 2026-12-31T20:44:33Z · @conductor

Every contract file named here exists with scenarios, and make contract-check MOD=mystcraft reports 0 problems. The scenarios are played in the harness step.
