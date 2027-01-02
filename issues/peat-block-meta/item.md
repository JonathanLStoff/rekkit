---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: downright-abject-wax
---

# Peat block meta 2 reads as humus in NEW

BlockSoil.getTypeFromMeta sends meta 2 to HUMUS; a placed soil_peat is not found in NEW, so its place and drop behaviour needs a decision.
