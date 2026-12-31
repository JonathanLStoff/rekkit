---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:xp-filledbucket
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-filledbucket-data', '@openblocks-filledbucket-tank', '@openblocks-filledbucket-tank-2', '@openblocks-xpjuice-fluid']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: filledbucket: the XP bucket item

The item holds 1000 mB of xpJuice (meta xpbucket). An empty bucket and xpJuice make it through the container registry (contained_fluid for the tooltip and fluid reads; empty_contents replaces a filled bucket emptied into a tank). Filling a bucket from a tank is in the tank ticket, not here. The stack size and durability come from the Java. Done: the item scenarios pass at their levels; no duplication path (the bucket is used only after the fluid moved).

Size: ~40k tokens.
Covers: filledbucket
Read first: spec Systems, Complete registry (this part)
Java: ItemFilledBucket, MetasBucket
Files: mods/openblocks/src/xp/filledbucket.rs, mods/openblocks/hooks/src/xp/filledbucket.rs

## Comments

### 2026-12-30T06:42:34Z · @domain-builder

[domain-builder] partial: The XP bucket empties into tanks and does nothing elsewhere: 4 of its 5 scenarios pass, the photo one is not played.
Files: mods/openblocks/src/xp/filledbucket.rs, mods/openblocks/hooks/src/xp/filledbucket.rs
STATUS: partial
TEST: played 4 of 5, 4 passed (stack of one, survival, creative, 2000 mB).
LEFT: Stopped by the token budget (3.06M billed), not by a finished check. Play the photo scenario with --drawn. The click on a block that is no tank was not played.
FOR A PERSON: the bucket sounds.
CORE-NEEDS: none

### 2026-12-30T08:01:39Z · @domain-builder

[domain-builder] done: The xp bucket gives 1000 mB to a tank and comes back empty in survival, stays full in creative, and does not stack.
Files: mods/openblocks/src/xp/filledbucket.rs, mods/openblocks/hooks/src/xp/filledbucket.rs
Final build native-050b304-44a6e270342f (run xpO, 10 of 10, a selection); most scenarios ran on native-050b304-4a15cafebbb9 (xpI, xpJ, and xpK to xpN with the corrected loot table). Between those builds only formatting and the handling of one ignored result in tank.rs changed. Contract filledbucket.json: 5 of 5 (4 in xpJ, 1 in xpL). For the double fill see openblocks-tank-block. LEFT OUT: Nothing I know of. ONLY A PERSON CAN JUDGE: The sound of filling. SHARED FILES: none. TEST: cargo test --manifest-path mods/openblocks/Cargo.toml: 196 passed. cargo clippy --all-targets -- -D warnings: clean. make hooks-cargo: 18 passed. make check-mods MOD=openblocks: OK. DEFERRED: none. CORE-NEEDS: none

## Resolution

### 2026-12-30T08:01:39Z · @conductor

The xp bucket gives 1000 mB to a tank and comes back empty in survival, stays full in creative, and does not stack.
