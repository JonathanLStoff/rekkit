---
created: 2026-12-24
updated: 2026-12-24
type: improvement
status: done
priority: normal
epic: self-improvement
labels: [swarm, quota]
closed: 2026-12-24
---

# Default Opus swarm orchestrator effort to medium

## Description

Running 1,236 Opus turns at --effort high produced 2.11M output/thinking tokens (billed at ~5x input rate), mostly on routine orchestration turns. Change Makefile SWARM_EFFORT default from high to medium (keep SWARM_EFFORT=high overridable) and verify via make swam-inf DRY_RUN=1.

## Comments

### 2026-12-24T23:23:23Z · @agent

Changed SWARM_EFFORT default from high to medium in Makefile and scripts/qa/run-swarm.sh; verified via make swam-inf DRY_RUN=1.
