---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: low
epic: soul-shards
---

# horizon: an opened menu with no block marks a chunk at i32::MIN and warns

A drawn game writes `[Render thread/WARN]: No data for position: chunk (-134217728, 0)` during the soul forge's shift-click scenarios (19 times in each of oxidized_shards' drawn runs d1, d2 and lgd; never in a headless run, never outside those scenarios).

-134217728 is `i32::MIN >> 4`. `horizon-client/src/game/network/remote/menus.rs` (about line 832) keeps the block entity of an opened menu under `(i32::MIN, 0, 0)` when the clicked block does not hold that container by its own test (`target.filter(holds).unwrap_or(...)`), and a later write to that menu's slots reaches `World::mark_dirty` (`horizon-client-render/src/world.rs`, about line 1376), which warns that the chunk is not loaded.

Read in the code, not stepped through: which write calls `mark_dirty`, and why it is only a shift-click. Nothing is lost by it: the scenarios pass and the server holds the right items. It does fail stage 8 of a drawn run.

Fix in the engine: do not mark a chunk for the marker position. Not to be hidden in planning/harness-allowed-warnings.txt.
