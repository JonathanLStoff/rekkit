---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: soul-shards-3-2
---

# scripts/pack_mod.py: accept block properties occludes and render_shape

make check-mods MOD=soul_shards fails on soul_crystal.json with "unknown block properties ['occludes', 'render_shape']", but the engine's BlockProperties (horizon-mod-package/src/content.rs 174-218) has both. Confirm the pinned horizon commit has them, then extend the allowlist; its other fields may be missing too (dynamic_light, push_reaction, destroy_overlay and others not tested). Blocks this ticket's gate, and the soul cage needs occludes: false too.
