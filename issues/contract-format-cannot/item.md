---
created: 2026-12-27
updated: 2026-12-27
type: feature
status: done
priority: normal
epic: thaumcraft-3-2-2
closed: 2026-12-27
closed_by: conductor
---

# The contract format cannot state a tinted overlay sprite

BlockMarkerRenderer draws ss_core.png#65 over #64, tinted with BlockMarkerItem.colors. 'faces' takes one sprite per face, so contract-check would accept 16 markers without their colour.

## Resolution

### 2026-12-28T03:15:22Z · @conductor

Fixed in scripts/fleet/brief.py: a contract's writer gets the contract format and sees the outline only.
