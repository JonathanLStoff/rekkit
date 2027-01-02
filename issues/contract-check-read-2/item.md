---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: gravity-gun-2-2
---

# contract-check: read contract_b, and report unknown scenario steps

make contract-check reads only <id>.contract, so a contract_b ticket's done condition cannot be checked with it. A step {"no_such_step": 1} in a scenario of an item not yet in the port was not reported.
