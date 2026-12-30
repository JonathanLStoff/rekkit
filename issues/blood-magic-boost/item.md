---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: blood-magic-3
---

# blood_magic: Boost potion gives no step height (+0.4) from the hooks

mob_effect JSON only accepts category and color; add the minecraft:step_height modifier while Boost is held and remove it after, with host living_replace_attribute_modifier / living_remove_attribute_modifier
