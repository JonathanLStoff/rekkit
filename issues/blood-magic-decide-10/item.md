---
created: 2026-12-29
updated: 2026-12-30
type: bug
status: fixed
priority: normal
epic: blood-magic-2
closed: 2026-12-30
---

# blood_rust: decide whether a lightning bolt spell fires for a player

A leaf read SpellLightningBolt#onOffensiveRangedRightClick as testing !checkAndSetItemOwner(...), so a real player's cast would fire nothing in the original; the existing lightning_bolt_projectile scenarios assume it fires. Not checked a second time.

## Resolution

### 2026-12-30T07:22:42Z · @issuectl

Decided: the casts fire (the original's inverted owner check is a bug); the LP charge stays. Recorded in planning/classic-bug-policy.md section 26.
