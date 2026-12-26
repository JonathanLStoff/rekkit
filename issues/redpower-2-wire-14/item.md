---
created: 2026-11-12
updated: 2026-11-12
type: feature
status: done
priority: normal
labels:
- mod
- mod:rustpower_2
- needs:rekkit_core
- path:mods/rustpower_2
- step:3
- tier:Hard
- wave:1
beads_id: rk-qst.3.226
epic: redpower-2-3-2
closed: 2026-11-12
---

# rustpower_2: wire flora into native_random_tick and chunk generation

Engine layer must call flora functions for growth, leaf decay, and jungle/plains/swamp worldgen.

## Beads import

- Beads id: `rk-qst.3.226`
- Beads status: `closed`
- Beads priority: `2`
- Beads type: `feature`
- Created (Beads): 2026-11-03T03:32:05Z
- Closed (Beads): 2026-11-08T14:12:43Z
- Close reason (Beads): Closed

## Comments

### 2026-11-12T16:47:57Z · @beads-import

[2026-11-03T03:50:00Z · Jonathan Stoff] [domain-builder] partial: flora_random_tick (flax, sapling) + rubber/indigo chunk_features done; hook wiring not done
Files: mods/rustpower_2/src/world/hooks.rs, mods/rustpower_2/src/lib.rs
Pure glue in src/world/hooks.rs (module world_hooks, 3 tests pass, clippy clean). The engine wiring is blocked: core's HorizonNativeMod lacks the hook and the mixin helpers live outside src/**. DEFERRED: calling it from a native hook.

### 2026-11-12T16:47:57Z · @beads-import

[2026-11-08T14:10:02Z · unknown] [domain-builder] complete: Completed implementation, verification, and tests for rk-qst.3.226
