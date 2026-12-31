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
blocked_by: ['@mystcraft-contract-symbol', '@mystcraft-contract-b-9']
---

# mystcraft: Symbol modifiers: value averaging, wraps, colour, gradient and sunset

Port the eighteen modifier kinds as the table in other_b1.md states: each pops its key, averages its default with the previous value, applies the wrap rules exactly, and pushes block, colour, gradient or sunset values. Done: level 3 scenarios pass for the wrap of north and east, the no-wrap of west and setting, and clear modifiers.

Size: ~150k tokens.
Covers: symbol_modifiers
Read first: spec 5. World generation & resources, 8. Hazards
Java: ModifierGradient#registerLogic, ModifierHorizonColor#registerLogic, ModifierClear#registerLogic
Files: mods/mystcraft/src/age/modifiers.rs
