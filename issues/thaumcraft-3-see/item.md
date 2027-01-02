---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: thaumcraft-3-8
---

# thaumrust_3: see the magic item's glow and the crystal core's rays in the game

Their textures are now made in the first client tick with a player. This follows the engine's source and compiles, but has not been played: check that both are drawn, that the log has no 'create_dynamic_texture' refusal, and that they are still drawn after leaving and rejoining a world.
