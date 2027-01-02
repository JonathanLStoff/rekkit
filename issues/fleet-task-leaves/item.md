---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: obsidian-pressure-plates-5
---

# fleet-task leaves the contract format out of a contract_b brief

The role file says the brief has the contract format when the ticket writes a contract; this one did not, so it had to be fetched with make contract-check SCHEMA=1 and from planning/harness.md.
