---
created: 2026-12-31
updated: 2026-12-31
type: task
status: done
priority: normal
epic: mystcraft-3-code
labels:
- key:other_b2-contracts-stars-a
- mod:mystcraft
- role:test-smith
- step:3
- ticket
closed: 2026-12-31
closed_by: conductor
---

# mystcraft: Contracts A: stars, dark stars, end sky and cloud colour (first)

Write the first contract of each pair: stars_normal (rarity 0.95, period 240000 ticks x wavelength, about 785 seeded stars at distance 100 from 1500 candidates, colour is the gradient at time, white by default), stars_dark (rarity 0.64, no stars), stars_end_sky (rarity 0.26, default grey 0.156, horizon 0, a sky cube of half size 100 in the gradient colour), color_cloud (rarity 1.0, cloud colour is the gradient at time, white by default). Done: each file exists and make contract-check passes for it.

Size: ~60k tokens.
Covers: stars_normal, stars_dark, stars_end_sky, color_cloud
Read first: spec 2. Systems
Files: planning/mods/mystcraft.contract/stars_normal.json, planning/mods/mystcraft.contract/stars_dark.json, planning/mods/mystcraft.contract/stars_end_sky.json, planning/mods/mystcraft.contract/color_cloud.json

## Resolution

### 2026-12-31T20:44:33Z · @conductor

Every contract file named here exists with scenarios, and make contract-check MOD=mystcraft reports 0 problems. The scenarios are played in the harness step.
