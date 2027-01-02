---
created: 2026-12-28
updated: 2026-12-29
type: feature
status: done
priority: normal
epic: thaumcraft-3
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: replay the worktable, altar, golem and wand scenarios in the game after the shared-code refactor

tc3-share-code moved the menu, shift-click, golem walking and wand-aim code into shared modules. Unit tests and clippy pass, but no in-game scenario was played, and most of the moved code calls the engine and has no unit test.

## Resolution

### 2026-12-29T06:55:42Z · @conductor

All worktable, altar, golem and wand scenarios replayed and passed after the refactor (runs F to J).
