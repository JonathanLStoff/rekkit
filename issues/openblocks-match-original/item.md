---
created: 2026-12-31
updated: 2026-12-31
type: bug
status: fixed
priority: normal
epic: openblocks-1-spec
labels:
- contract
- mod:openblocks
- spec-writer
- step:1
closed: 2026-12-31
closed_by: conductor
---

# openblocks: match the original: the outline (spec-writer)

Differs from the original (duplicate), for spec-writer:
- openblocks:cannon: balkons_weaponmod already ports cannon: one mod owns it (move it to crates/rekkit_core or keep it in balkons_weaponmod and mark this entry "shared_with": "balkons_weaponmod", using its id or a c: tag), or say why it differs ("not_shared": "why")

Recheck: make contract-check MOD=openblocks

## Resolution

### 2026-12-31T20:03:49Z · @conductor

No difference from the original any more (make contract-check)
