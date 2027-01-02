---
created: 2026-12-30
updated: 2026-12-30
type: feature
status: done
priority: normal
epic: openblocks-3-code
closed: 2026-12-30
closed_by: conductor
---

# openblocks contract slimalyzer: two attributes have no scenario

contract-check: 'damage goes 0 to 1 plays openblocks:slimalyzer.signal at the holder, not on the way back' and 'no holder sets damage 0'. The second cannot happen in the port: an item without a holder is never ticked (ItemSlimalyzer.java:46-48 is a guard only).

## Resolution

### 2026-12-30T22:46:34Z · @conductor

Both statements have tests; the sound passed in jn1 and the one-in-ten chunk test in jn4.
