---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: icbm-5-extract
---

# BZhaDan explosive block template is a placeholder minecraft:stone; the native hook template for the explosive behaviour (priming, placement by id, facing) is not set

block_data in gen_carriers.py uses minecraft:stone; the explosive must not behave as a stone cube
