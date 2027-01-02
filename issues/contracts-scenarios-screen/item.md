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

# Contracts: scenarios with a screen query and no photo hang an undrawn game

## Description

## Resolution

### 2026-12-31T09:08:10Z · @conductor

Solved in the script (scripts/qa/run_part.py, 80b451427): a scenario that asks for the open screen is played with a window. Counted over all traces: without a window 14 of 19 such queries hung, with one 0 of 337. The seven tried pass (sc1).
