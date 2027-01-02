---
created: 2026-12-31
updated: 2026-12-31
type: task
status: done
priority: normal
epic: mystcraft-3-code
labels:
- key:other_b2-contracts-zero-nosea-age-a
- mod:mystcraft
- role:test-smith
- step:3
- ticket
closed: 2026-12-31
closed_by: conductor
---

# mystcraft: Contracts A: zero and no-sea modifiers and the age symbol set (first)

Write the first contract of each pair: a level 3 scenario for mod_zero (rarity 0.87, pops wavelength and pushes 0 averaged with it, so a previous period halves), for no_sea (rarity 0.96, pushes the air block with the SEA tag, so the sea fill is air), and for age_symbols (each registered symbol is found by its id with its rarity and poem words, and an age with a symbol pops and pushes through the controller). Level 4 scenario: a world with no_sea shows no sea fill. Done: each file exists and make contract-check passes for it.

Size: ~60k tokens.
Covers: mod_zero, no_sea, age_symbols
Read first: spec 2. Systems
Files: planning/mods/mystcraft.contract/mod_zero.json, planning/mods/mystcraft.contract/no_sea.json, planning/mods/mystcraft.contract/age_symbols.json

## Resolution

### 2026-12-31T20:44:33Z · @conductor

Every contract file named here exists with scenarios, and make contract-check MOD=mystcraft reports 0 problems. The scenarios are played in the harness step.
