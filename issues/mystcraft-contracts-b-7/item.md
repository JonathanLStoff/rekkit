---
created: 2026-12-31
updated: 2026-12-31
type: task
status: done
priority: normal
epic: mystcraft-3-code
labels:
- key:other2_a-contracts-weather-2-b
- mod:mystcraft
- role:test-smith
- step:3
- ticket
closed: 2026-12-31
closed_by: conductor
---

# mystcraft: Contracts B: weather-2 (weather_cloudy, weather_norm, weather_fast, weather_slow)

Write the second, independent contract for these features from the part spec alone, without copying the other contract ticket: weather_cloudy: L3: registers an age symbol with rarity 0.82 | L4: rain 1.0 and fixed overcast biome; weather_norm: L3: registers an age symbol with rarity 0.93 | L4: rain 12000 on, 168000 cooldown; thunder 12000 on, 168000 cooldown; weather_fast: L3: registers an age symbol with rarity 0.89 | L4: rain cooldown base 6000; thunder 6000 on, 84000 cooldown; weather_slow: L3: registers an age symbol with rarity 0.89 | L4: rain 24000 on, 336000 cooldown; thunder 24000 on, 336000 cooldown. Done: each file exists and make contract-check passes for it.

Size: ~60k tokens.
Covers: weather_cloudy, weather_norm, weather_fast, weather_slow
Read first: spec 2. Systems
Files: planning/mods/mystcraft.contract_b/weather_cloudy.json, planning/mods/mystcraft.contract_b/weather_norm.json, planning/mods/mystcraft.contract_b/weather_fast.json, planning/mods/mystcraft.contract_b/weather_slow.json

## Resolution

### 2026-12-31T20:44:32Z · @conductor

Every contract file named here exists with scenarios, and make contract-check MOD=mystcraft reports 0 problems. The scenarios are played in the harness step.
