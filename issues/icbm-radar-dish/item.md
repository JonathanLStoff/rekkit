---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: icbm-3-code
---

# rustbm: radar dish turning is not drawn (model sheet and block entity submit)

xuanZhuan is kept in the station record (spin 0.05 per scanning tick) but nothing draws it. Needs mods/icbm/content/assets/icbm/textures/entity/radar.png and block_entity_submit with model_part and rotate_about, as mods/buildrust glue/laser.rs does.
