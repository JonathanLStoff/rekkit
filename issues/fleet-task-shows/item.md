---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: obsidian-pressure-plates-5
---

# fleet-task shows writer B the scenario names of writer A

The brief of a contract_b ticket prints '26 scenario(s) already in the contract for these' with every name from <id>.contract/, which tells the second writer what the first one tested. It should leave them out for a contract_b ticket.
