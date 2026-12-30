---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: blood-magic-2
---

# blood_magic: tamed stats unused

Java health untamed/tamed: angel 50/50, guardian 30/50, bile 200/100, winged 200/100, golem 10/20, ice 30/50, boulder 50/60, shade 100/50, grunts 200/200, elementals 100/100; melee untamed/tamed 2/4 angel, winged, golem, ice; 7/6 boulder, shade. Port: stats.rs holds the pairs, but demon_placer::place spawns an owned demon with only the owner entry, and no reader of the tamed values was seen
