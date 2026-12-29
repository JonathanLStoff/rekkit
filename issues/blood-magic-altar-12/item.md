---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: blood-magic-3
---

# blood_magic: altar per-tick glue calling altar::cycle

Needs checkAndSetAltar, the 20-tick fluid syphon in the same method (TEAltar.java:407-419), reading the slot orb's ownerName and tier from item data into CycleEnv.bound_orb, and calling Cycle::due, start (on fill, right-click, sacrifice too) and tick each world tick.
