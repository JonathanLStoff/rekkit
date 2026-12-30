---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: blood-magic-2
---

# blood_magic: a carried bound armour piece is bound to its holder

The Java class has no inventory tick: it binds on right-click, damage or repair. bound.rs binds in inventory_tick. No scenario tests it.
