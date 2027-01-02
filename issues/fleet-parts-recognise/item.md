---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: soul-shards
closed: 2026-12-28
closed_by: conductor
---

# fleet-parts: recognise TE*, TESR* and GUI* classes

soul_shards' TESoulCage, TESoulForge, TESoulTower, TESRSoulTower and GUISoulForge were put in 'other', so the block_entities list held only the containers.

## Comments

### 2026-12-28T15:08:55Z · @conductor

Fixed in 9519beb2 on feat/soul_shards (offered to chore/port-tooling).
