---
created: 2026-12-24
updated: 2026-12-24
type: improvement
status: done
priority: high
epic: self-improvement
labels: [swarm, quota]
closed: 2026-12-24
---

# Stop Opus 5.6 from coding and grepping directly via Bash

## Description

Opus ran 834 Bash calls (215 file writes via heredoc/python, 113 sed -n, 67 grep, 43 Java decompile reads) vs 72 Agent spawns, with 594/744 turns issuing 1 serial tool call at 235k context (~95% of total quota burn). Update scripts/qa/swarm-prompt.txt to forbid Opus from reading assets/decompiled/, grepping horizon/crates/, or writing bulk .py/.json/.rs files directly via Bash; delegate all scouting/bulk edits to Haiku and batch shell verification commands with &&.

## Comments

### 2026-12-24T23:23:23Z · @agent

Updated scripts/qa/swarm-prompt.txt to forbid Opus 5.6 from reading assets/decompiled/, grepping horizon/crates/, or writing bulk files via Bash heredocs/inline python, and to batch shell checks with &&.
