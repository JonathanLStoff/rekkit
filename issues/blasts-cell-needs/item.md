---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: icbm-3-code
closed: 2026-12-28
---

# blasts: Cell needs bedrock and obsidian flags

Antimatter, red matter and nuclear compare registry ids to find bedrock and obsidian because Cell has no kind field. This breaks the rule against run-time string compares.
