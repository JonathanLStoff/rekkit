---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: blood-magic-2
---

# blood_magic: upgrades in worn bound armour do nothing and cost no LP

Java BoundArmour#tickInternalInventory runs them each tick up to the blood shard level and charges LP each 200 ticks. bound.rs has no such tick.
