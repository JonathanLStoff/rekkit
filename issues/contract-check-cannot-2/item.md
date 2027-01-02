---
created: 2026-12-27
updated: 2026-12-27
type: feature
status: open
priority: normal
epic: tooling-test-writers
---

# contract-check cannot check the second contract copy (contract_b)

Contract B tickets are done when contract-check lists nothing missing in this copy, but contract_check.py --contract planning/mods/thaumrust_3.contract_b only reports that the outline is missing, and its help shows no option for the second copy. The writer cannot prove the done condition.
