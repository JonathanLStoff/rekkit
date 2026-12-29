---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: icbm-3-code
closed: 2026-12-28
---

# blasts/mod.rs: Cell needs bedrock and obsidian flags

nuclear and any blast with bedrock or obsidian rules compares registry ids because Cell has no kind field; the rule against run-time string compares is bent here.
