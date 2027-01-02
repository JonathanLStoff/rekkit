---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: icbm-3-code
---

# rustbm: proximity_detector cannot be powered: its template minecraft:iron_block has no powered state, so native_set_block_property returns false (horizon base.rs:4565 via property_change) and block_signal never reads true

mods/icbm/content/data/icbm/horizon/block/proximity_detector.json uses template iron_block (gen_base.py line 44 loop, BLOCKS). Give it a state_properties powered entry (see applied_energistics crafting_monitor.json state_properties), or a template with powered. Then the lamp test can light.
