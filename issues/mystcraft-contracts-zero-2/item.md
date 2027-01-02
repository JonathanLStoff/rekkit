---
created: 2026-12-31
updated: 2026-12-31
type: task
status: done
priority: normal
epic: mystcraft-3-code
labels:
- key:other_b2-contracts-zero-nosea-age-b
- mod:mystcraft
- role:test-smith
- step:3
- ticket
closed: 2026-12-31
closed_by: conductor
---

# mystcraft: Contracts A: zero and no-sea modifiers and the age symbol set (second)

Write the second, independent contract of each pair for mod_zero, no_sea and age_symbols, from the part spec alone and without copying other_b2-contracts-zero-nosea-age-a. Done: each file exists and make contract-check passes for it.

Size: ~60k tokens.
Covers: mod_zero, no_sea, age_symbols
Read first: spec 2. Systems
Files: planning/mods/mystcraft.contract_b/mod_zero.json, planning/mods/mystcraft.contract_b/no_sea.json, planning/mods/mystcraft.contract_b/age_symbols.json

## Comments

### 2026-12-31T20:42:45Z · @test-smith

[test-smith] done: Wrote second contract_b files for mod_zero (1 scenario), no_sea (2 scenarios), age_symbols (0 scenarios; not_observable reasons). make contract-check MOD=mystcraft passes. No duplicates existed in contract_b.
Files: planning/mods/mystcraft.contract_b/mod_zero.json, planning/mods/mystcraft.contract_b/no_sea.json, planning/mods/mystcraft.contract_b/age_symbols.json
age_symbols is a base class with no own behaviour, so it has no scenario. mod_zero rarity and averaged wavelength are not printed by any command. Game not started; changed, not seen in game.

## Resolution

### 2026-12-31T20:42:45Z · @conductor

Wrote second contract_b files for mod_zero (1 scenario), no_sea (2 scenarios), age_symbols (0 scenarios; not_observable reasons). make contract-check MOD=mystcraft passes. No duplicates existed in con
