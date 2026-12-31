---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: acceptably-dirty-gold
---

# ccrustsensors: put block_entities-controller-peripheral after other-lua-programs and other-lua-small

It include_str!s their files; without the edge it can start before they exist and not compile.
