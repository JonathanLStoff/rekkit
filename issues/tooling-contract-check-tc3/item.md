---
created: 2026-12-27
updated: 2026-12-27
type: feature
status: open
priority: normal
epic: tooling-test-writers
---

# tooling: contract-check and the e2e dry run cannot check a contract_b copy

Tickets for contract B ask for make contract-check to list nothing missing in this copy, but it and e2e-mod DRY_RUN read only <id>.contract. An option to choose the copy would let writer B check its own files without a scratch folder and without seeing copy A.
