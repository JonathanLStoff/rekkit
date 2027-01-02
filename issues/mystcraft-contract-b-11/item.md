---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: mystcraft-2-scaffold
labels:
- key:other_b1-contract_b-explosions
- mod:mystcraft
- role:test-smith
- step:2
- ticket
- needs-split
---

# mystcraft: Contract B: explosion effects

Write the second contract for explosions: drops versus no drops, and the air-above-solid rule for fire. Done: make contract-check clean for explosions.

Size: ~50k tokens.
Covers: explosions
Read first: spec 8. Hazards
Java: ExplosionEffectBreakBlocks#apply
Files: planning/mods/mystcraft.contract_b/explosions.json

## Comments

### 2026-12-31T20:42:17Z · @test-smith

[test-smith] partial: age_creation_from_book: 1 scenario (book use moves the player out of overworld/nether/end). Other six left empty: not observable by a command.
Files: planning/mods/mystcraft.contract_b/explosions.json, planning/mods/mystcraft.contract_b/biome_symbol.json, planning/mods/mystcraft.contract_b/biome_controller_native.json, planning/mods/mystcraft.contract_b/biome_controller_sized.json, planning/mods/mystcraft.contract_b/age_creation_from_book.json, planning/mods/mystcraft.contract_b/age_chunk_generation.json, planning/mods/mystcraft.contract_b/age_sky_light_weather.json
explosions: no command runs a blast. biome_symbol: tooltip check needs an open screen, not written. biome_controller_native, biome_controller_sized, age_chunk_generation: biome layout, column and light not reported. age_sky_light_weather: colours, rain strength and freezing not reported. make contract-check MOD=mystcraft passes with 0 problems; harness not run.

### 2026-12-31T20:42:17Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.
