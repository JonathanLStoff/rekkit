---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: icbm-2-scaffold
---

# entities fragment, flying_block, light_beam: no scenario in their own contract

These attributes are blast-driven. Their checks sit in the blast contracts, but the entity files have no scenario of their own. Add summon-based scenarios (flying_block needs the NBT keys for blockID, metadata, gravity; light_beam needs life and colour keys) after the keys are read from the Java.
