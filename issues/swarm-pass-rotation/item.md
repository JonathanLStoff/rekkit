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

# Rotate swarm passes before compaction amnesia

## Description

In session be75a40a, Pass #1 ran 1,236 turns, swelled to 366k context (235k avg), and compacted 8 times, causing rule drift (scripts written in tmp/qa/, 108k-line runtime.rs churn). Add --max-compactions (default 2) and --max-turns (default 120) rotation to scripts/qa/claude_supervised.py and scripts/qa/run-swarm.sh, plus a 5-line structured handoff header in tmp/qa/swarm-journal.md so each pass restarts cleanly at 0k context.

## Comments

### 2026-12-24T23:23:23Z · @agent

Added --max-compactions (default 2, exit 46) and --max-turns (default 120, exit 47) rotation in scripts/qa/claude_supervised.py + scripts/qa/run-swarm.sh + Makefile, and added the 5-line HANDOFF header template to scripts/qa/swarm-prompt.txt.
