---
created: 2026-12-27
updated: 2026-12-27
type: improvement
status: open
priority: low
---

# e2e harness: a scenario that acts outside its area is not told

## Description

The runner clears only a scenario's `area` (6 by 6 when it names none). A step's position counts from 2 blocks inside that area, so a step at x greater than width - 3 works on whatever stands beside it. In hellfish.json the sixth mob was summoned outside the floor and was gone 3 seconds later, which looked like a fault in the port. rusty_nether_ores now names the area each scenario uses.

Steps with an `at` outside their area were also found in 20 InrustrialCraft 2 scenarios and 1 of Railcraft's (nobody has looked at whether that matters there). `make contract-check` could report them, since it reads the same files.
