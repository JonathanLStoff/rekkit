---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: open
priority: normal
epic: tooling-test-writers
---

# tooling: contract-compare ignores --help and prints the other writer's contracts

`make contract-compare MOD=<id> ARGS=--help` runs the comparison, so a test writer who asks for usage sees the other writer's work.
