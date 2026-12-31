---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: mystcraft-3-code
labels:
- key:other_b2-modifiers-zero-nosea
- mod:mystcraft
- role:domain-builder
- step:3
- ticket
blocked_by: ['@mystcraft-age-modifiers', '@mystcraft-contracts-zero', '@mystcraft-contracts-zero-2']
---

# mystcraft: Age modifiers: zero wavelength and no sea; symbol rarity and word tables

Register the zero-wavelength modifier and the no-sea modifier (pushes the air block with the SEA tag), and load the rarity and poem-word rows for all modifier ids in this part. Done: level 3 scenarios pass for both ids; level 4 scenario shows a world with no sea fill when no_sea is present.

Size: ~60k tokens.
Covers: age_symbols, mod_zero, no_sea
Read first: spec 2. Systems
Java: ModifierZero#registerLogic, ModifierNoSea#registerLogic, SymbolRarityData#initialize, SymbolPoemData#initialize
Files: mods/mystcraft/src/symbols/modifiers_b.rs
