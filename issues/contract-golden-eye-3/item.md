---
created: 2026-12-30
updated: 2026-12-30
type: bug
status: fixed
priority: normal
epic: openblocks-3-code
closed: 2026-12-30
closed_by: conductor
---

# contract golden_eye_entity: "tp @s @e[...]" stops the whole run

run_part.py reads the words after "tp @s" as numbers (ValueError). In "a thrown eye with damage 4 ..." and "a learned eye ..."; the "ee3 fix" versions use teleport.

## Resolution

### 2026-12-31T02:49:23Z · @conductor

Corrected in 3414e5ed9: no contract file holds that command any more (searched). The harness's own weakness is noted in openblocks.names.md.
