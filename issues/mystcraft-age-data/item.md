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
blocked_by: ['@mystcraft-contract-age', '@mystcraft-contract-b-10']
---

# mystcraft: Age data: identity, instability, content lists, saved record

Store the age's name, seed, spawn, visited flag, world time, base instability, instability flag, pages, symbols and effects as the table in other_b1.md lists, saved per age id in the world's saved data. Done: level 3 and level 5 scenarios pass (the record reloads with every field).

Size: ~110k tokens.
Covers: age_saved_data
Read first: spec 2. Systems, 5. World generation & resources
Java: AgeData#getAge, AgeData#getMPAgeData
Files: mods/mystcraft/src/age/age_data.rs
