---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: open
priority: normal
epic: tooling-test-writers
---

# tooling: make contract-compare ARGS=--help runs the comparison

It ignores --help and prints what both copies contain, so a test writer asking for help sees the other writer's work.
