---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: mystcraft-3-code
labels:
- key:other2_b-contracts-age-provider-b
- mod:mystcraft
- role:test-smith
- step:3
- ticket
- needs-split
---

# mystcraft: Contracts B: age-provider (age_dimension_provider, age_creation_from_book)

Write the second, independent contract for these features from the part spec alone, without copying the other contract ticket: age_dimension_provider: L3: each age is its own dimension with save folder DIM_MYST<id> | L4: time advances and skips to sunrise when all players sleep | L5: spawn point is kept across reloads; age_creation_from_book: L3: first use of a dimension id creates the age with name Age <id> and a seed from the world seed | L3: an age book carries the dimension id, name and Generate Platform flag. Done: each file exists and make contract-check passes for it.

Size: ~60k tokens.
Covers: age_dimension_provider, age_creation_from_book
Read first: spec Ages
Files: planning/mods/mystcraft.contract_b/age_dimension_provider.json, planning/mods/mystcraft.contract_b/age_creation_from_book.json

## Comments

### 2026-12-31T20:42:21Z · @test-smith

[test-smith] partial: age_creation_from_book: 1 scenario (book use moves the player out of overworld/nether/end). Other six left empty: not observable by a command.
Files: planning/mods/mystcraft.contract_b/explosions.json, planning/mods/mystcraft.contract_b/biome_symbol.json, planning/mods/mystcraft.contract_b/biome_controller_native.json, planning/mods/mystcraft.contract_b/biome_controller_sized.json, planning/mods/mystcraft.contract_b/age_creation_from_book.json, planning/mods/mystcraft.contract_b/age_chunk_generation.json, planning/mods/mystcraft.contract_b/age_sky_light_weather.json
explosions: no command runs a blast. biome_symbol: tooltip check needs an open screen, not written. biome_controller_native, biome_controller_sized, age_chunk_generation: biome layout, column and light not reported. age_sky_light_weather: colours, rain strength and freezing not reported. make contract-check MOD=mystcraft passes with 0 problems; harness not run.

### 2026-12-31T20:42:22Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.
