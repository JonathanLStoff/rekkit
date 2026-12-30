---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: balkons-weaponmod-2-2
---

# balkons_weaponmod spec: a bullet's first-tick hit is 24, never 25

'Musket bullet entity' (334-341): the tick counter goes up before the hit test. The ticket's '24 or 25' is wrong; the scenario asks for 24.
