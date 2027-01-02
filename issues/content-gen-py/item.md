---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# content_gen.py and pack_mod.py: accept {id, components} creative-tab entries, then add the golem placer variants

Horizon accepts object entries (horizon/docs/modding/src/how-to/content-mods.md, creative tabs), but content_gen.py:238 crashes with 'unhashable type: dict' and pack_mod.py --check-only fails with 'items must be a non-empty list of item ids'. Once fixed, add for each core c: {"id": "thaumrust_3:<kind>", "components": {"minecraft:custom_data": {"core": c}, "minecraft:custom_model_data": {"strings": ["c"]}}}, tallow 1,3,4; straw 1,2,3; iron guardian 1,2,3,4, after each plain item. Alternatively add them natively with edit_creative_mode_tab_contents.

## Resolution

### 2026-12-28T06:33:30Z · @conductor

Settled since, a decision already taken (no creative tab entry, as the original), or the same as another issue.
