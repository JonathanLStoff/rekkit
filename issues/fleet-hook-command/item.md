---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: open
priority: normal
epic: tooling-test-writers
---

# fleet hook: a command that was refused before running is counted as already run

A compound command holding four `make java-show` calls was refused by the permission check and never ran. Running each alone was then refused by scripts/fleet/hook.sh with 'You already ran ... it is still in your context above', though no output was ever shown. The hook should record a command only after it has run.
