---
created: 2026-12-30
updated: 2026-12-30
type: bug
status: fixed
priority: normal
epic: openblocks-3-code
closed: 2026-12-30
closed_by: conductor
---

# check-mods: pack_mod.py must know the block key collision_context_shapes (and outline_context_shapes)

`make check-mods MOD=openblocks` refuses data/openblocks/horizon/block/ropeladder.json with "unknown keys ['collision_context_shapes']". The engine takes the key (horizon docs, how-to/content-mods.md, "Entity-context shape declarations") and the game loads and uses it. Without it no mob can pass a rope ladder. Until the script knows it, the gate of the whole mod fails.

## Resolution

### 2026-12-30T05:19:48Z · @conductor

The engine's reader (horizon-mod-package content.rs, its test at 6073) takes both keys on a block; both are now in pack_mod.py and the rope ladder file is accepted.
