---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: content-gen writes no tint for contract items whose notes give a colour

The generated client items of the six shards had no tints, though the sprite is grey and the contract notes give each colour, and neither content-gen nor contract-check reported it. Other tinted items may be grey unnoticed; a tint field in the contract would let both tools handle it.

## Resolution

### 2026-12-28T06:33:29Z · @conductor

Now part of tc3-content-loose-2.
