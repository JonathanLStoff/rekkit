---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: tooling-test-writers
---

# pack_mod: accept the block property push_reaction

check-mods refuses it as unknown, but Horizon supports it (horizon-mod-package/src/content.rs, values PUSH_PULL, PUSH, POPPED, IMMOVEABLE, IGNORE_ENTITY). arcane_door should then get IMMOVEABLE and nitor POPPED (BlockNitor:12, material agi.q, taken to be circuits).
