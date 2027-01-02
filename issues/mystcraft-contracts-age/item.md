---
created: 2026-12-31
updated: 2026-12-31
type: task
status: done
priority: normal
epic: mystcraft-3-code
labels:
- key:other2_b-contracts-age-provider-a
- mod:mystcraft
- role:test-smith
- step:3
- ticket
closed: 2026-12-31
closed_by: conductor
---

# mystcraft: Contracts A: age-provider (age_dimension_provider, age_creation_from_book)

Write one scenario per attribute for these features from the part spec: age_dimension_provider: L3: each age is its own dimension with save folder DIM_MYST<id> | L4: time advances and skips to sunrise when all players sleep | L5: spawn point is kept across reloads; age_creation_from_book: L3: first use of a dimension id creates the age with name Age <id> and a seed from the world seed | L3: an age book carries the dimension id, name and Generate Platform flag. Done: each file exists and make contract-check passes for it.

Size: ~60k tokens.
Covers: age_dimension_provider, age_creation_from_book
Read first: spec Ages
Files: planning/mods/mystcraft.contract/age_dimension_provider.json, planning/mods/mystcraft.contract/age_creation_from_book.json

## Resolution

### 2026-12-31T20:44:31Z · @conductor

Every contract file named here exists with scenarios, and make contract-check MOD=mystcraft reports 0 problems. The scenarios are played in the harness step.
