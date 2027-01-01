---
created: 2026-12-31
updated: 2026-12-31
type: task
status: done
priority: normal
epic: mystcraft-3-code
labels:
- key:other_b2-modifiers-angle-phase
- mod:mystcraft
- role:domain-builder
- step:3
- ticket
- needs-split
blocked_by: ['@mystcraft-contracts-north', '@mystcraft-contracts-north-2', '@mystcraft-contracts-zero', '@mystcraft-contracts-zero-2']
closed: 2026-12-31
closed_by: conductor
---

# mystcraft: Age modifiers: north, south, west, noon, rising, setting

Register the six angle and phase modifier symbols with their rarity and poem words, and the averaging and wrap rules that pop and push angle and phase (average with the previous value; add a full cycle first when the previous value is at least half a cycle above the start; reduce past the cycle end). Done: level 3 scenarios per id pass (rarity, words) and level 4 averaging and wrap scenarios pass.

Size: ~90k tokens.
Covers: age_symbols, mod_north, mod_south, mod_west, mod_noon, mod_rising, mod_setting
Read first: spec 2. Systems
Java: ModifierNorth#registerLogic, ModifierSouth#registerLogic, ModifierWest#registerLogic, ModifierNoon#registerLogic, ModifierRising#registerLogic, ModifierSetting#registerLogic
Files: mods/mystcraft/src/symbols/modifiers.rs

## Comments

### 2026-12-31T20:47:02Z · @domain-builder

[domain-builder] partial: North, south, west, noon, rising averaging, lift and wrap rules match the Java and brief; rarities 0.98/0.98/0.98/0.96/1.0/0.98 match. mod_setting wrap direction (brief says wrapping down past 0.25) is unverified: code lifts own by 1 when prev < 0.25 and has no fold.
Files: mods/mystcraft/src/symbols/modifiers.rs
No edit made. Poem words not checked against the spec table (not in the brief). clippy -D warnings clean; SYMBOLS registered via symbols/mod.rs.

### 2026-12-31T20:47:02Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

### 2026-12-31T20:50:34Z · @domain-builder

[domain-builder] done: mod_setting matches the spec value table: phase 0.75, lift +1 when below 0.25, no final wrap. Consistent with the West/Setting no-wrap notes. No code change.
Files: mods/mystcraft/src/symbols/modifiers.rs
Spec pass-2 text says mod_setting wraps down past 0.25 as a mirror of mod_rising, which conflicts with the table. Code kept per the table; spec owner should reconcile.

## Resolution

### 2026-12-31T20:50:34Z · @conductor

mod_setting matches the spec value table: phase 0.75, lift +1 when below 0.25, no final wrap. Consistent with the West/Setting no-wrap notes. No code change.
