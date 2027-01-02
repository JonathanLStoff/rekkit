---
created: 2026-12-30
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
closed: 2026-12-30
closed_by: conductor
---

# flag contract: no scenario for the selection box and the missing collision

contract-check asks for a level-3 scenario; the shapes are in the block file, but nobody measured them in the game.

## Comments

### 2026-12-31T03:53:54Z · @domain-builder-pro

[domain-builder-pro] done: The flag has its level-3 scenario and it passes; a second one covers the east and west walls
Files: planning/mods/openblocks.contract/zz_left.json
STATUS done. The contract already held "a player falls through a flag; the outline is a thin post, on a wall flat across it"; it passed in ffc and ffk. New: "ff4 the outline of a flag on an east or west wall ...", passed in ffm (final build, native-050b304-1f60dcedb755) and ffc. It failed once in ffk because my eye trial before it left the player without gravity; that trial now puts it back. The shapes match BlockFlag.func_149719_a (63-75) with setupDimensionsFromCenter taking half sizes, and func_149668_a (59-61) returning null. TEST: cargo test (domain crate) 870 pass; clippy of the domain crate clean, of the hooks crate one warning, not mine (crane/draw_line.rs:121, useless f64::from). DEFERRED: see above. CORE-NEEDS: none.

## Resolution

### 2026-12-31T03:53:54Z · @conductor

The flag has its level-3 scenario and it passes; a second one covers the east and west walls
