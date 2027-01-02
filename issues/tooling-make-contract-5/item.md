---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: open
priority: normal
epic: tooling-test-writers
---

# tooling: make contract-check SCHEMA=1 prints the format instead of checking the files

The ticket's done condition is 'the files follow make contract-check SCHEMA=1', but the command validates nothing, so a badly formed contract would not be caught by it.
