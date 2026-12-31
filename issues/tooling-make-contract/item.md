---
created: 2026-12-27
updated: 2026-12-27
type: feature
status: open
priority: normal
epic: tooling-test-writers
---

# tooling: make contract-check cannot check the contract_b copy

ARGS=--contract is ignored and the default folder is read, so a second writer who runs the check the ticket asks for sees results from the other writer's copy, which the two-writer rule forbids. A COPY=b option would fix it.
