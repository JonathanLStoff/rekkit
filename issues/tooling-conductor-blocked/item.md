---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: open
priority: normal
labels: [tooling]
---

# conductor skill: a mod blocked on a person must be needs-info, not deferred

## Description

The conductor rules say 'Blocked: issuectl update <epic> --status deferred', but guard.py takes deferred for finished and keeps the session going on contract differences; tracker.py maps blocked to needs-info. Correct the line in .agents/agents/conductor/agent.md, then make agents.
