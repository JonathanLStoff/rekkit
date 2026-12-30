---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: obsidian-pressure-plates
closed: 2026-12-28
closed_by: conductor
---

# scripts/pack_mod.py: allow the block property 'instrument'

The pinned engine (horizon-mod-package/src/content.rs:205) accepts it, but the packer's list of known block properties (near line 82) lacks it, so check-mods fails for the eight plates. It blocks this ticket: add it, then rerun make check-mods MOD=oxidized_pressure_plates COMPLETE=1 and make agent-gate. ignited_by_lava and skip_same_block_faces, from the same engine commit, are not found in scripts/ either.
