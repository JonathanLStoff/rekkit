---
created: 2026-12-31
updated: 2026-12-31
type: bug
status: fixed
priority: normal
epic: openblocks-4-check
closed: 2026-12-31
closed_by: conductor
---

# openblocks: cannon: a target over 128 blocks away is announced but not taken

## Description

## Resolution

### 2026-12-31T09:04:19Z · @conductor

Repaired in 80b451427: a target at any distance is taken (TileEntityCannon#setTarget has no bound). Played: 130 blocks (fx8g). Unit test: how far short each shot falls, up to 400 blocks. The speed limit beyond about 430 blocks is in openblocks.differences.md.
