---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: blood-magic-2
---

# blood_magic outline: fire grunts burn for 10 and 15 seconds, not ticks

EntityMinorDemonGruntFire:24 and EntityMinorDemonGruntGuardianFire:24 call func_70015_d (setFire), which takes seconds; features.json says ticks.
