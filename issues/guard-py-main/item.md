---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: open
priority: normal
epic: nether-ores-8
---

# guard.py: the main session is held to a subagent's token budget

Right after a main-session command containing `make fleet-task BEAD=... ROLE=...`, the guard applied the 500k subagent budget to the whole session and refused Bash and Grep. The cause is inferred from the timing; the guard's code was not read.
