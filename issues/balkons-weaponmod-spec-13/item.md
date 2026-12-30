---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: balkons-weaponmod-2-2
---

# balkons_weaponmod spec: weapon push is capped at 0.4 up, sprinting too (line 472)

WM_PhysHelper#knockBack adds the sprint lift, then 0.4, then caps the vertical motion at 0.4
