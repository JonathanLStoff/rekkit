---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: mystcraft-3-code
labels:
- key:other_b2-modifiers-angle-phase
- mod:mystcraft
- role:domain-builder
- step:3
- ticket
blocked_by: ['@mystcraft-contracts-north', '@mystcraft-contracts-north-2', '@mystcraft-contracts-zero', '@mystcraft-contracts-zero-2']
---

# mystcraft: Age modifiers: north, south, west, noon, rising, setting

Register the six angle and phase modifier symbols with their rarity and poem words, and the averaging and wrap rules that pop and push angle and phase (average with the previous value; add a full cycle first when the previous value is at least half a cycle above the start; reduce past the cycle end). Done: level 3 scenarios per id pass (rarity, words) and level 4 averaging and wrap scenarios pass.

Size: ~90k tokens.
Covers: age_symbols, mod_north, mod_south, mod_west, mod_noon, mod_rising, mod_setting
Read first: spec 2. Systems
Java: ModifierNorth#registerLogic, ModifierSouth#registerLogic, ModifierWest#registerLogic, ModifierNoon#registerLogic, ModifierRising#registerLogic, ModifierSetting#registerLogic
Files: mods/mystcraft/src/symbols/modifiers.rs
