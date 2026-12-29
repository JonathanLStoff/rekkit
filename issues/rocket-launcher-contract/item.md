---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: icbm-2-scaffold
---

# rocket_launcher contract: sprite and max_stack not read from the Java

ItFaSheQi sets no icon index and no max stack; the base ItemElectric and ItIC2ElectricItem were not read. Read them, then add sprite and max_stack to planning/mods/icbm.contract/rocket_launcher.json via gen_contracts_missiles.py.
