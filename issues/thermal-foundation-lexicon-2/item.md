---
created: 2026-12-31
updated: 2026-12-31
type: task
status: done
priority: normal
epic: thermal-foundation-3
labels:
- key:lexicon-ore-rules
- mod:thermal_foundation
- role:domain-builder
- step:3
- ticket
closed: 2026-12-31
closed_by: conductor
---

# thermal_foundation: Lexicon preferred-ore rules

Preferred-ore rules and ore lists in src/lexicon.rs, with no hook calls. Done: make contract-check clean once the lexicon tickets close; the ore-list level 1 scenarios pass.

Size: ~90k tokens.
Read first: spec Lexicon (tome), study and transmute screens, ore lists, pickup, integrations
Files: mods/thermal_foundation/src/lexicon.rs

## Comments

### 2026-12-31T20:54:54Z · @domain-builder

[domain-builder] done: Lexicon rules checked against spec; no change needed.
Files: mods/thermal_foundation/src/lexicon.rs
Hooks must call can_transmute, transmute_counts, pickup_converts, pickup_split, resolve_stack, delivery, is_valid, default_listed, cycle, empower_sound. TConstruct, EE3 and MFR plugin tables are not in this file.

## Resolution

### 2026-12-31T20:54:54Z · @conductor

Lexicon rules checked against spec; no change needed.
