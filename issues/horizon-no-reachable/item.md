---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: icbm-3-code
---

# horizon: no reachable level clip, regenerate chunks, set clock time or entity discard on ServerHost

levels.rs LevelsHost (level_clip, level_regenerate_chunks, level_set_clock_time) and EntitiesServerHost (entity_discard) are not callable from a mod's &mut dyn ServerHost; no other mod calls them. Needed for Regenerate, DayTime, Discard and exposure from a clip.
