---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: mystcraft-3-code
labels:
- key:other_b2-contracts-angle-phase-a
- mod:mystcraft
- role:test-smith
- step:3
- ticket
---

# mystcraft: Contracts A: north, south, west, noon, rising and setting modifiers (first)

Write the first contract of each pair for these six angle and phase modifiers from the part spec: a level 3 scenario per id (rarity 0.98 for north, south, west and setting, 0.96 for noon, 1.0 for rising, and the poem words), and level 4 scenarios for the push and averaging: north pushes 0 and south 180 and west 270 averaged with the popped angle (wrap at 360); noon averages the phase with 0.5; rising adds 1 when the popped phase is at least 0.75 and reduces below 1; setting averages with 0.75 and wraps down past 0.25. Done: each file exists and make contract-check passes for it.

Size: ~60k tokens.
Covers: mod_north, mod_south, mod_west, mod_noon, mod_rising, mod_setting
Read first: spec 2. Systems
Files: planning/mods/mystcraft.contract/mod_north.json, planning/mods/mystcraft.contract/mod_south.json, planning/mods/mystcraft.contract/mod_west.json, planning/mods/mystcraft.contract/mod_noon.json, planning/mods/mystcraft.contract/mod_rising.json, planning/mods/mystcraft.contract/mod_setting.json
