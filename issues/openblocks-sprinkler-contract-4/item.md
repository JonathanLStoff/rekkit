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

# openblocks: sprinkler contract: four scenarios allow fewer ticks than the harness needs

49 mB, 9 mB and 28 to 30 mB are over before the first read (run s32, 28 ticks and more); take the 'cc fix' versions. TileEntitySprinkler lines 159-162 and 165 drain in ticks 0, 20, 40

## Resolution

### 2026-12-31T00:35:14Z · @conductor

The four corrected scenarios are merged (aac2641ae); all passed in s34.
