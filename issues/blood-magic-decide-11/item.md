---
created: 2026-12-29
updated: 2026-12-30
type: bug
status: fixed
priority: normal
epic: blood-magic-3
closed: 2026-12-30
---

# blood_rust: decide whether Teleport, Watery Grave and Lightning Bolt (ranged, melee) casts fire or do nothing

The lead's recorded decision and the Java say they charge LP and do nothing; the code and the contracts make them fire.

## Resolution

### 2026-12-30T07:22:42Z · @issuectl

Decided: the casts fire (the original's inverted owner check is a bug); the LP charge stays. Recorded in planning/classic-bug-policy.md section 26.
