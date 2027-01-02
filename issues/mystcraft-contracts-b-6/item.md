---
created: 2026-12-31
updated: 2026-12-31
type: task
status: done
priority: normal
epic: mystcraft-3-code
labels:
- key:other2_a-contracts-weather-1-b
- mod:mystcraft
- role:test-smith
- step:3
- ticket
closed: 2026-12-31
closed_by: conductor
---

# mystcraft: Contracts B: weather-1 (weather_on, weather_off, weather_rain, weather_storm, weather_snow)

Write the second, independent contract for these features from the part spec alone, without copying the other contract ticket: weather_on: L3: registers an age symbol with rarity 0.82 and poem words Sustain, Static, Tradition, Stimulate | L4: rain strength is 1.0 while the age has it; weather_off: L3: registers an age symbol with rarity 0.76 | L4: rain strength is 0.0 while the age has it; weather_rain: L3: registers an age symbol with rarity 0.82 | L4: rain strength 1.0 and fixed rain biome; weather_storm: L3: registers an age symbol with rarity 0.82 | L4: rain and thunder 1.0 and fixed storm biome | L4: lightning strikes follow the storm's chance check; weather_snow: L3: registers an age symbol with rarity 0.82 | L4: rain 1.0 and fixed snow biome, snow below height. Done: each file exists and make contract-check passes for it.

Size: ~60k tokens.
Covers: weather_on, weather_off, weather_rain, weather_storm, weather_snow
Read first: spec 2. Systems
Files: planning/mods/mystcraft.contract_b/weather_on.json, planning/mods/mystcraft.contract_b/weather_off.json, planning/mods/mystcraft.contract_b/weather_rain.json, planning/mods/mystcraft.contract_b/weather_storm.json, planning/mods/mystcraft.contract_b/weather_snow.json

## Resolution

### 2026-12-31T20:44:32Z · @conductor

Every contract file named here exists with scenarios, and make contract-check MOD=mystcraft reports 0 problems. The scenarios are played in the harness step.
