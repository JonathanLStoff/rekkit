---
created: 2026-12-31
updated: 2026-12-31
type: task
status: done
priority: normal
epic: mystcraft-3-code
labels:
- key:other2_b-contracts-chunks-sky-a
- mod:mystcraft
- role:test-smith
- step:3
- ticket
closed: 2026-12-31
closed_by: conductor
---

# mystcraft: Contracts A: chunks-sky (age_chunk_generation, age_sky_light_weather)

Write one scenario per attribute for these features from the part spec: age_chunk_generation: L4: the same chunk coordinates always give the same terrain | L4: populate uses the age seed mixed with chunk position; age_sky_light_weather: L3: sky, fog and cloud colours come from the age controller with rain and storm tints | L4: rain and storm strengths update each tick and reach clients | L4: freezing and snow follow the biome temperature rule. Done: each file exists and make contract-check passes for it.

Size: ~60k tokens.
Covers: age_chunk_generation, age_sky_light_weather
Read first: spec Chunk generation, Sky, light and weather
Files: planning/mods/mystcraft.contract/age_chunk_generation.json, planning/mods/mystcraft.contract/age_sky_light_weather.json

## Resolution

### 2026-12-31T20:44:32Z · @conductor

Every contract file named here exists with scenarios, and make contract-check MOD=mystcraft reports 0 problems. The scenarios are played in the harness step.
