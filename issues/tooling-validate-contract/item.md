---
created: 2026-12-27
updated: 2026-12-27
type: feature
status: open
priority: normal
epic: tooling-test-writers
---

# Tooling: validate a contract_b copy on its own

The ticket asks that contract-check list nothing missing in this copy, but contract-check OWNER=test-smith gave the same answer before and after the file was written, and the e2e dry run's step count did not change, so a broken second copy would go unnoticed until the merge.
