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

# outline: the squid rides the player, not the player the squid

SquidFilmFlam.java:18 asks for the player's rider and line 27 calls squid.func_70078_a(target); the outline and flim_flam_squid say the player rides it

## Resolution

### 2026-12-31T02:08:39Z · @conductor

Corrected in the outline, features.json and the contract in d54b39af6.
