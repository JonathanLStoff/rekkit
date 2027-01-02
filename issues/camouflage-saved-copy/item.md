---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: icbm-2-scaffold
---

# camouflage: saved copy key in writer A is 'jiaHaoMa', a Java field name, not a saved key name

mods/icbm/gen_contracts_contraption.py camouflage scenarios use expect_data on jiaHaoMa; the spec names the saved keys, and the key must be checked against it
