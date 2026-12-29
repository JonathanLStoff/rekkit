---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: blood-magic-2
---

# blood_magic: brief meta numbers for base items are off from ItemComponents index

Brief gives tool_core meta 8, paradigm_plate 9, living_brace 30, soul_runic_plate 31, etc.; Java ITEM_NAMES index gives 26, 8, 31, 30. Writer A and the builder must use the Java index.
