---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: blood-magic-2
---

# blood_magic: lower_guardian and bile_demon melee is fixed

Java 7 + nextInt(15) = 7..21 and +0.4 upward push on a landed hit. Port: attribute attack_damage 14, Melee::Roll and Hit::Kick never applied (SEEN only holds grunts and elementals; Kick is a no-op)
