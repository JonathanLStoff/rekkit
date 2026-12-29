---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: blood-magic-2
---

# blood_magic outline: base component metas wrong for 21 ids

features.json and the outline give metas that do not match ItemComponents.ITEM_NAMES indexes (ItemComponents.java:17-51, index = meta). Correct metas: tool_core 26, paradigm_plate 8, output_spell_cable 9, input_spell_cable 14, fire_core 10, icy_core 11, gusty_core 12, earthen_core 13, cracked_runic_plate 15, runic_plate 16, imbued_runic_plate 17, unattuned_core 18, offensive_core 19, defensive_core 20, environmental_core 21, power_core 22, reduction_core 23, potency_core 24, obsidian_brace 25, living_brace 31, soul_runic_plate 30. The contracts carry the Java index and say the outline's number in notes.
