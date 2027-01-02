---
created: 2026-12-28
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: call mound::tick and mound::stopped from hooks/src/lib.rs, then run the gate and the burial_mound scenario

Blocks tc3-mound-feature. In mods/thaumrust_3/hooks/src/lib.rs add `glue::worldgen::mound::tick(host);` after `glue::worldgen::infused::tick(host);` in the level tick, and `glue::worldgen::mound::stopped();` after `glue::worldgen::hilltop::stopped();` in server_stopped. Without them /place feature thaumrust_3:burial_mound reports success and builds nothing, and agent-gate fails on dead code. Then run make agent-gate MOD=thaumrust_3 and make e2e-mod MOD=thaumrust_3 ONLY=burial_mound.

## Resolution

### 2026-12-29T05:12:19Z · @conductor

Done by tc3-mound-feature: lib.rs calls both; the burial mound scenarios pass in the game.
