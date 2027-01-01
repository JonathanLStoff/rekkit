---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: mystcraft-3-code
labels:
- key:other_b1-age-data
- mod:mystcraft
- role:domain-builder
- step:3
- ticket
- needs-split
blocked_by: ['@mystcraft-contract-age', '@mystcraft-contract-b-10']
---

# mystcraft: Age data: identity, instability, content lists, saved record

Store the age's name, seed, spawn, visited flag, world time, base instability, instability flag, pages, symbols and effects as the table in other_b1.md lists, saved per age id in the world's saved data. Done: level 3 and level 5 scenarios pass (the record reloads with every field).

Size: ~110k tokens.
Covers: age_saved_data
Read first: spec 2. Systems, 5. World generation & resources
Java: AgeData#getAge, AgeData#getMPAgeData
Files: mods/mystcraft/src/age/age_data.rs

## Comments

### 2026-12-31T20:46:58Z · @domain-builder

[domain-builder] partial: age/age_data.rs is empty (2 bytes). The saved record lives in hooks/src/ages.rs (ages.json, AgeSpec serialized per slot, spawn stored beside it). Visited flag, base instability flag, world time, pages and a resend marker are not in AgeSpec or any module.
Files: mods/mystcraft/src/age/age_data.rs
Not built: needs hooks/src/ages.rs (outside my folders) to persist the extra fields. clippy -D warnings clean. Name, seed, symbols, instability and effects already round-trip through AgeSpec serde derives.

### 2026-12-31T20:46:58Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

### 2026-12-31T20:50:29Z · @domain-builder

[domain-builder] partial: Saved age record already keeps name, seed, symbols, instability, effects, weather, sky, spawn via ages.json. No field added. visited is in the spec save list but nothing sets or reads it; world time is the engine's dimension time.
Files: mods/mystcraft/hooks/src/ages.rs, mods/mystcraft/src/age/spec.rs
age_data.rs is 0 bytes and unused. Instability enabled flag lives per slot in instability.json (commands.rs), not in ages.json; that is saved, so no loss. Adding visited would be dead code until the linking step that marks it exists.

### 2026-12-31T20:50:29Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.
