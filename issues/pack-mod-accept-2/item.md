---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: thaumcraft-3-4
---

# pack_mod: accept the block property redstone_conductor

The engine has it in BlockProperties, but make check-mods says "unknown block properties". Then set it true on amber_block and amber_bricks (BlockCosmeticOpaque:67-73, normal cube). Other newer properties, such as skip_same_block_faces, may be missing too (not checked).
