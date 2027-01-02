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

# openblocks hooks clippy: four lines of other groups fail with -D warnings

hooks/src/paint/mixer.rs:339 fetch_update is deprecated (try_update); gadgets/info_book_screen.rs:189 and glider/entity.rs:320 cmp_owned; world/cannon.rs:243 needless borrow.

## Comments

### 2026-12-30T22:42:10Z · @domain-builder

[domain-builder] done: The four lines are changed as clippy asks.
Files: mods/openblocks/hooks/src/paint/mixer.rs, mods/openblocks/hooks/src/gadgets/info_book_screen.rs, mods/openblocks/hooks/src/glider/entity.rs, mods/openblocks/hooks/src/world/cannon.rs
TEST: make hooks-cargo clippy --all-targets -D warnings was clean with these four lines. The last run fails on ONE new line in src/maps/projector.rs:101 (deref on an immutable reference), a file of the other agent who is at work there. The four lines change no behaviour; of the four places only the cannon was played (aa1).

## Resolution

### 2026-12-30T22:42:10Z · @conductor

The four lines are changed as clippy asks.
