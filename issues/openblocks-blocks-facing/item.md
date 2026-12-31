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

# openblocks: blocks with a facing need the rotate and mirror hooks for structures

block_state_rotated's text: a mod block without a `rotate` part turns as its template does. The target's template is glass, so a structure block would lose its direction. Probably true of every block of ours with a facing on such a template; I looked at the target only.

## Comments

### 2026-12-31T03:54:02Z · @domain-builder-pro

[domain-builder-pro] done: All 23 blocks whose block file has a facing or axis turn and mirror with a structure, through one shared part
Files: mods/openblocks/src/base/turning.rs, mods/openblocks/src/base/mod.rs, mods/openblocks/src/guide/block_model.rs, mods/openblocks/hooks/src/base/turning.rs, mods/openblocks/hooks/src/base/mod.rs, mods/openblocks/hooks/src/lib.rs, planning/mods/openblocks.contract/zz_left.json
STATUS done. Rule in ox::base::turning, engine part in hooks base::turning; a unit test reads the block files and fails when a new block with facing or axis is not in the list. Passed in ffl (final build, native-050b304-1f60dcedb755) and ffj: four ways (also by a structure block with LOAD, mirror and rotation), six ways, axis, the twelve ways of a guide, and all 23 blocks plus the ladder in one structure turned a quarter. The ladder needs no part: it turned on a build without it in the list (ffi). Its failures in ffa and ffd were my trial (its facing is the side of its wall). CHOICE, the original has no structure blocks: a guide's top points only up, north or west, so where it would point east or south the guide gets half a turn more; mirrored, one of its three ways is wrong, never the upright one. NOT DONE: directions kept in saved data instead of the block state do not turn (see follow_up). TEST: cargo test (domain crate) 870 pass; clippy of the domain crate clean, of the hooks crate one warning, not mine (crane/draw_line.rs:121, useless f64::from). DEFERRED: see above. CORE-NEEDS: none.

## Resolution

### 2026-12-31T03:54:03Z · @conductor

All 23 blocks whose block file has a facing or axis turn and mirror with a structure, through one shared part
