---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: mystcraft-3-code
labels:
- key:other_b1-symbol-modifiers
- mod:mystcraft
- role:domain-builder-pro
- step:3
- ticket
- needs-split
blocked_by: ['@mystcraft-contract-symbol', '@mystcraft-contract-b-9']
---

# mystcraft: Symbol modifiers: value averaging, wraps, colour, gradient and sunset

Port the eighteen modifier kinds as the table in other_b1.md states: each pops its key, averages its default with the previous value, applies the wrap rules exactly, and pushes block, colour, gradient or sunset values. Done: level 3 scenarios pass for the wrap of north and east, the no-wrap of west and setting, and clear modifiers.

Size: ~150k tokens.
Covers: symbol_modifiers
Read first: spec 5. World generation & resources, 8. Hazards
Java: ModifierGradient#registerLogic, ModifierHorizonColor#registerLogic, ModifierClear#registerLogic
Files: mods/mystcraft/src/age/modifiers.rs

## Comments

### 2026-12-31T20:48:17Z · @domain-builder-pro

[domain-builder-pro] partial: Only nine modifier kinds are registered (north, east, south, west, noon, end, rising, setting, clear). The wrap rules for north and east match the spec. Zero, half, full, double, noSea, block, color, gradient and horizonColor are missing, so gradient and sunset values are never set. src/age/modifiers.rs is an empty file; the logic is in src/symbols/modifiers.rs, which another worker owns, so nothing was edited.
Files: mods/mystcraft/src/age/modifiers.rs, mods/mystcraft/src/symbols/modifiers.rs
Reported only (src/symbols and src/age are another worker's). Modifier ids in symbols/modifiers.rs lines 74-130. Averaging helper not checked in this pass.

### 2026-12-31T20:48:17Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.
