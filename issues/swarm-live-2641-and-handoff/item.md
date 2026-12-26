---
created: 2026-12-24
updated: 2026-12-24
type: task
status: needs-info
priority: normal
epic: self-improvement
labels: [swarm, 26.4.1]
---

# Track needs-live-26.4.1 mod state and unblock 26.4.1 live game verification

## Description

In be75a40a, rustpower_2 could not be marked complete in tmp/qa/swarm-completed.txt because Minecraft 26.4.1 resources are not prepared on this PC (only 26.3 is present) and blulectric_engine waits on BuildRust MJ. Add a tmp/qa/swarm-needs-live.txt state in scripts/qa/run-swarm.sh so compile/contract-clean mods advance cleanly, prepare 26.4.1 resources once played in the official launcher, and decide whether to keep or remove rustpower_2:wrench (no Java class in decompiled jars).

## Comments

### 2026-12-24T23:23:23Z · @agent

Implemented tmp/qa/swarm-needs-live.txt in scripts/qa/run-swarm.sh and scripts/qa/swarm-prompt.txt so compile/contract-clean mods advance cleanly. Remaining human-only steps: (1) play Minecraft 26.4.1 once in the official launcher so Horizon can prepare 26.4.1 resources, (2) decide whether to keep or remove rustpower_2:wrench.
