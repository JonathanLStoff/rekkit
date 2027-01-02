---
created: 2026-12-27
updated: 2026-12-27
type: feature
status: open
priority: normal
epic: tooling-test-writers
---

# contract-check cannot check a contract_b folder

scripts/contract_check.py always reads <id>.contract beside the outline, so a second writer whose ticket asks for a clean contract-check has to build a scratch copy. An option naming the contract folder would do.
