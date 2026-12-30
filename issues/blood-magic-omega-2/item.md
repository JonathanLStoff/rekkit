---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: blood-magic-2
---

# blood_magic: omega set takes 0.81 off a hit that goes past armour, Java 0.45

glue/bound.rs PENETRATION 0.9 is used for omega too; OmegaArmour#getArmourPenetrationReduction is 0.5.
