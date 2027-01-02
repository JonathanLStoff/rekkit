---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: mystcraft-3-code
labels:
- key:biome_gen-contracts-b
- mod:mystcraft
- role:test-smith
- step:3
- ticket
- needs-split
---

# mystcraft: Contracts B: biome symbol and biome controllers

Write the second, independent contract of each pair for the same five features, from the part spec alone and without copying biome_gen-contracts-a. Done: each file exists and make contract-check passes for it.

Size: ~60k tokens.
Covers: biome_symbol, biome_controller_single, biome_controller_tiled, biome_controller_native, biome_controller_sized
Read first: spec World generation & resources
Files: planning/mods/mystcraft.contract_b/biome_symbol.json, planning/mods/mystcraft.contract_b/biome_controller_single.json, planning/mods/mystcraft.contract_b/biome_controller_tiled.json, planning/mods/mystcraft.contract_b/biome_controller_native.json, planning/mods/mystcraft.contract_b/biome_controller_sized.json

## Comments

### 2026-12-31T20:42:30Z · @test-smith

[test-smith] partial: age_creation_from_book: 1 scenario (book use moves the player out of overworld/nether/end). Other six left empty: not observable by a command.
Files: planning/mods/mystcraft.contract_b/explosions.json, planning/mods/mystcraft.contract_b/biome_symbol.json, planning/mods/mystcraft.contract_b/biome_controller_native.json, planning/mods/mystcraft.contract_b/biome_controller_sized.json, planning/mods/mystcraft.contract_b/age_creation_from_book.json, planning/mods/mystcraft.contract_b/age_chunk_generation.json, planning/mods/mystcraft.contract_b/age_sky_light_weather.json
explosions: no command runs a blast. biome_symbol: tooltip check needs an open screen, not written. biome_controller_native, biome_controller_sized, age_chunk_generation: biome layout, column and light not reported. age_sky_light_weather: colours, rain strength and freezing not reported. make contract-check MOD=mystcraft passes with 0 problems; harness not run.

### 2026-12-31T20:42:30Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.
