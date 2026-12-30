---
created: 2026-12-27
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# tooling: pack_mod.py --check-only refuses data/<id>/horizon/entity_type/*.json

Horizon documents entity_type as a content folder (horizon/docs/modding/src/how-to/content-mods.md:905), but make check-mods allows only block, item, mob_effect, creative_tab, menu and fluid. thaumrust_3 cannot pass check-mods until entity_type is allowed, and every other entity ticket hits this too. Rerun check-mods for this ticket afterwards.

## Resolution

### 2026-12-28T05:25:37Z · @conductor

Done since: built, decided or fixed by a later ticket (lk-register, aura-8, angry, firebat, golem-4, falling, the tool fixes), or the same as another open issue.
