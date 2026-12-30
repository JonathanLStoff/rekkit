---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: blood-magic-2
---

# blood_magic: decide whether a lightning bolt spell fires for a player

A leaf read SpellLightningBolt#onOffensiveRangedRightClick as testing !checkAndSetItemOwner(...), so a real player's cast would fire nothing in the original; the existing lightning_bolt_projectile scenarios assume it fires. Not checked a second time.
