---
created: 2026-12-31
updated: 2026-12-31
type: bug
status: open
priority: normal
epic: mystcraft-2-scaffold
---

# contract_check.py: expect_item given as a string crashes the check

vacuous_scenario does expect_item + [">=1"] on a str, so make contract-check MOD=mystcraft exits with TypeError
