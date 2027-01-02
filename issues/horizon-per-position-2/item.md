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

# horizon: per-position procedural block model is not an engine hook

The path's sub-boxes depend on each block's position, and the engine offers no per-position model. The plan bakes 16 variants (planning/mods/openblocks.md, path); the features file calls the hook a gap, so the engine may need a per-position model hook or the bake stays.

## Resolution

### 2026-12-30T00:42:38Z · @conductor

No engine gap: 16 baked variants picked by position, already the plan in the simple part, looks the same to a player.
