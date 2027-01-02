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
- needs-split
blocked_by: ['@mystcraft-age-modifiers', '@mystcraft-contracts-zero', '@mystcraft-contracts-zero-2']
---

# mystcraft: Age modifiers: zero wavelength and no sea; symbol rarity and word tables

Register the zero-wavelength modifier and the no-sea modifier (pushes the air block with the SEA tag), and load the rarity and poem-word rows for all modifier ids in this part. Done: level 3 scenarios pass for both ids; level 4 scenario shows a world with no sea fill when no_sea is present.

Size: ~60k tokens.
Covers: age_symbols, mod_zero, no_sea
Read first: spec 2. Systems
Java: ModifierZero#registerLogic, ModifierNoSea#registerLogic, SymbolRarityData#initialize, SymbolPoemData#initialize
Files: mods/mystcraft/src/symbols/modifiers_b.rs

## Comments

### 2026-12-31T21:08:31Z · @domain-builder

[domain-builder] partial: mod_zero averages 0 with the popped wavelength (correct), no_sea pushes AIR with the Sea tag (correct), rarity table entries for mod_zero 0.87, mod_half 0.95, mod_full 0.96, mod_double 0.95, no_sea 0.96 match brief. No code change. Level 4 scenario not checked in game.
Files: mods/mystcraft/src/symbols/modifiers_b.rs
Hooks crate currently fails to compile in another file, so hook use is unverified.

### 2026-12-31T21:08:31Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.
