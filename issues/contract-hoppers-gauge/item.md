---
created: 2026-12-30
updated: 2026-12-31
type: bug
status: fixed
priority: normal
epic: openblocks-3-code
closed: 2026-12-31
closed_by: conductor
---

# contract: the hopper's gauge is the fluid's inside, not its frame

As for the bottler. In 'the tank bar grows upward ...' use "gauge": [143, 21, 11, 31], "size": [176, 151] and "fill": 0.34 at 680 mB (13.6 - 3 of 31), 1 at full. Failed as written in jjd2, passed so in jjd4.

## Resolution

### 2026-12-31T14:25:25Z · @conductor

Read in the contract as it stands today by the lead: gauge [143, 21, 11, 31] and 0.34 are in. Passed so in jjd4.
