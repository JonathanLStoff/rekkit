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

# openblocks: /dev/null does not place a block that carries data

See LEFT (3). Nothing is lost: the block stays inside.

## Comments

### 2026-12-31T03:54:11Z · @domain-builder-pro

[domain-builder-pro] done: Already done by openblocks-devnull-code (second report): nothing to change; filled chest, shulker box and tank are now proven
Files: planning/mods/openblocks.contract/zz_left.json
STATUS done. The bead is older than the code: devnull.rs already queues such a click and lets a stand-in use the item at the end of the level tick. No code changed. Passed in ffl (final build, native-050b304-1f60dcedb755) and ffj: filled chest twice, the second one joining the first to a double chest, each with its own items; filled shulker box in survival and creative; tank with 4000 mB, which stays inside when the player stands in the cell. Items in the block, in /dev/null and on the ground were checked. NOT PROVEN: changing the hand in the same tick as the click (by code only). TEST: cargo test (domain crate) 870 pass; clippy of the domain crate clean, of the hooks crate one warning, not mine (crane/draw_line.rs:121, useless f64::from). DEFERRED: see above. CORE-NEEDS: none.

## Resolution

### 2026-12-31T03:54:11Z · @conductor

Already done by openblocks-devnull-code (second report): nothing to change; filled chest, shulker box and tank are now proven
