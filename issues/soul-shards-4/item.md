---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: soul-shards
labels:
- mod:oxidized_shards
- step:4
- story
blocked_by: ['@soul-shards-3-2']
closed: 2026-12-28
closed_by: conductor
---

# oxidized_shards: 4 Check

## Description

## Comments

### 2026-12-28T17:21:01Z · @conductor

For the parity-critic: contract-check does not compare the soul crystal's texture (drawn by code). Compare content's crystal.png with the archive's, and the model's cubes, turning and pulse with ModelSoulTower and TESRSoulTower.

## Resolution

### 2026-12-28T19:58:41Z · @conductor

Gate, check-mods COMPLETE=1 and contract check clean. Parity check a failed on 1 major and 8 minors, b passed with 7 minors; all fixed or decided in the spec (commit 0bb52f28). Open: the creative tab's file name (oxidized-shards-fix-tab) waits for an approval.
