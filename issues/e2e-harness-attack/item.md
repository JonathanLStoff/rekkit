---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: open
priority: normal
epic: nether-ores-8
---

# e2e harness: the attack step aims, waits 20 ticks, then hits without aiming again

In trace_neth4 and trace_neth12 the hellfish moved during the wait and the attack was refused as out of reach or hidden. Waiting first and aiming just before the hit would stop this for every roaming mob.
