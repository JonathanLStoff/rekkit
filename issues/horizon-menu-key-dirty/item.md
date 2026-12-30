---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: low
epic: thaumcraft-3
labels:
- horizon
- step:8
- mod:thaumrust_3
---

# horizon: a mod menu's dummy key is marked dirty and warns 'No data for position'

When a client opens a mod block's menu, `game/network/remote/menus.rs` (about line 832) keeps its container under the key `(i32::MIN, 0, 0)`, because the clicked block is no vanilla container. The first slot change then calls `World::mark_dirty` for that key, and `horizon-client-render/src/world.rs:1376` logs `WARN No data for position: chunk (-134217728, 0)` three times.

Seen with thaumrust_3's infusion altar (the wand put in its slot). No effect on play. Fix in the engine: do not mark a menu-only key dirty. Until then it is a candidate for `planning/harness-allowed-warnings.txt`, which a person edits.
