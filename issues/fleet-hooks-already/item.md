---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: open
priority: normal
epic: tooling-test-writers
---

# fleet hooks: the 'already ran' guard refuses a command whose first run failed or was blocked

make spec-toc was blocked by another guard, and make java-show failed with 'No rule to make target' from the wrong folder; both were then refused as already in context although no output was ever shown.
