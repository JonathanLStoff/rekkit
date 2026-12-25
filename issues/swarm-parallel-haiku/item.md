---
created: 2026-12-24
updated: 2026-12-24
type: improvement
status: done
priority: high
epic: self-improvement
labels: [swarm, throughput]
closed: 2026-12-24
---

# Enable 3-4 parallel background Haiku workers per batch

## Description

56 of 64 subagent batches in be75a40a spawned only 1 foreground Haiku agent serially (bg=0, 0 Agent Teams) because scripts/fleet/guard.py hardcodes MAX_SUBAGENTS=2. Add REKKIT_MAX_SUBAGENTS env override (default 2, exported as 4 by scripts/qa/run-swarm.sh) in scripts/fleet/guard.py and instruct Opus in scripts/qa/swarm-prompt.txt to fan out 3-4 disjoint Haiku workers in one turn with run_in_background=true.

## Comments

### 2026-12-24T23:23:23Z · @agent

Added REKKIT_MAX_SUBAGENTS env override in scripts/fleet/guard.py (default 2, exported as 4 by scripts/qa/run-swarm.sh / Makefile) and updated scripts/qa/swarm-prompt.txt to require 3-4 parallel run_in_background Haiku workers per turn.
