---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: soul-shards-2-2
---

# contract-check: check scenario steps before the port exists

With the block missing from the port, contract_check.py reports only 'in the contract, not in the port'. A copy with the step {"nonsense": 1} and an uncovered scenario gave the same output, so a test writer cannot validate a contract at step 2.
