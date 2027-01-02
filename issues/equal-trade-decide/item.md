---
created: 2026-12-27
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3-4
closed: 2026-12-28
closed_by: conductor
---

# Equal Trade: decide how a remembered block with a rotated state is paid for

WorldTicker#swapTicks looks for an inventory item with the remembered block's metadata, so in the original a sideways log (metadata 4) can never be paid for. The spec keeps the whole block state but does not say whether the plain item pays for it. No scenario tests this.

## Resolution

### 2026-12-28T21:15:47Z · @conductor

Question goes to the review tc3-review-aura.
