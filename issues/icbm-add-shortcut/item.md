---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: icbm-3-code
---

# rustbm: add a shortcut-free EMP signal for explosive block entities (EZhaDan setDead)

blast.rs emp_body (line ~541) discards only entities tagged lit; Java kills every EZhaDan in the cube. Confirm the tag covers all explosive block entities.
