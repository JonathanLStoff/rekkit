---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: thaumcraft-3-4
---

# contract_check.py --contract with a wrong path reports a match

Given a folder that does not exist, or a contract folder instead of the features.json, it prints 'matches its contract' instead of an error, a false pass.
