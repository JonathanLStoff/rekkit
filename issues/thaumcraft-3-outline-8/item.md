---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: open
priority: normal
epic: thaumcraft-3-4
---

# thaumrust_3: outline attribute 'brings back a chest with its contents' does not match the Java

ItemPortableHole.createHole:45 refuses any block with a block entity and always passes null as the TileHole's block entity (line 52), so a hole never replaces a chest. The Portable Hole spec section agrees; the Empty Space section ('remembers the block and block entity') describes TileMemory code that createHole never exercises. Reword the attribute to 'leaves a chest in its way whole with its contents'. The scenario tests that behaviour and covers the attribute under its present text.
