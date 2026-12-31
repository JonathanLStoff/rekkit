---
created: 2026-12-30
updated: 2026-12-31
type: bug
status: fixed
priority: normal
epic: openblocks-3-code
closed: 2026-12-31
closed_by: conductor
---

# outline: the squid rides the player, not the player the squid

SquidFilmFlam.java:18 asks for the player's rider and line 27 calls squid.func_70078_a(target); outline and flim_flam_squid say the player rides it, and false when the player rides something

## Resolution

### 2026-12-31T14:25:26Z · @conductor

Done: planning/mods/openblocks.parts/enchant.md line 141 says that the squid rides the player and that a living rider refuses it.
