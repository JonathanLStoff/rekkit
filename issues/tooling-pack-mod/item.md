---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: soul-shards-3-2
closed: 2026-12-28
closed_by: conductor
---

# tooling: pack_mod.py must accept {id, components} stacks in creative_tab items

make check-mods MOD=soul_shards fails on the tab the spec asks for (six soul shards with different damage). First confirm Horizon's tab loader takes such entries; if it does not, the tab needs plain ids and build_creative_mode_tab_contents in the hooks.

## Comments

### 2026-12-28T17:21:16Z · @conductor

Fixed in 96f0e385.
