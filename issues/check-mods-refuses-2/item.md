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

# check-mods refuses creative-tab stacks with components

scripts/pack_mod.py validate_creative_tab_json (line 230) takes only plain item ids, but Horizon reads {id, components} entries (horizon-mod-package/src/content.rs:852-863). Allow them (and check that content_gen.py keeps them).

## Resolution

### 2026-12-28T05:53:31Z · @conductor

pack_mod.py fixed; the rest is in the tickets it-content-placers-a, it-golem-placer and tc3-content-loose-ends.
