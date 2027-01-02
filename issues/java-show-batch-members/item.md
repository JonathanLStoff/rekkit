---
created: 2026-12-24
updated: 2026-12-24
type: improvement
status: done
priority: normal
epic: self-improvement
labels: [tooling, quota]
closed: 2026-12-24
---

# Support batched multi-member java-show calls and cap Haiku subagent turns

## Description

10 of 32 Haiku subagents exceeded the 60-turn cap (max 158 turns, 96 serial 1-method java_outline.py show calls). Update scripts/java_outline.py show to accept multiple MEMBER arguments in one invocation (capped at 200 lines total) so Haiku reads 4-6 short methods per turn, and tighten scripts/qa/swarm-prompt.txt Haiku briefs to <=3 files and <=25 turns.

## Comments

### 2026-12-24T23:23:23Z · @agent

Upgraded scripts/java_outline.py show to accept multiple Class#member specs in one call (capped at --max-lines 200) and tightened Haiku briefs in scripts/qa/swarm-prompt.txt to <=3 files / <=25 turns.
