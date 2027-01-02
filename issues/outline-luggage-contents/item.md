---
created: 2026-12-29
updated: 2026-12-29
type: feature
status: done
priority: normal
epic: openblocks-2-scaffold
closed: 2026-12-29
closed_by: conductor
---

# outline: luggage with contents on the ground is invulnerable and never despawns (missing attribute)

openblocks/common/LuggageDropHandler.java lines 13-31: EntityItem of ItemLuggage with a tag is set invulnerable on join (shouldPreventDespawn) and gets extra life 19880127 on ItemExpireEvent. Not in luggage's attributes in planning/mods/openblocks.features.json; add it so a contract can test it (drop the bag with contents, wait past the despawn time).

## Resolution

### 2026-12-30T02:21:37Z · @conductor

Not missing: it is the feature luggage_drop; its text was corrected in acbe0fca, and the settle ticket asks for its scenarios.
