---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: soul-shards-4
labels:
- step:4
- mod:oxidized_shards
- role:parity-critic
closed: 2026-12-28
closed_by: parity-critic
---

# oxidized_shards: parity check a

Check mode, first half: the Rust and the content against the spec and the original's Java (assets/decompiled/soulshards). Every difference is a finding: file, line, what the Java does (class and method), what the port does.

Yours: soul cage (states, filling, tiers, timer, waves, crowd limit, redstone, drops, light, look), soul forge (fuel, times, stalls, sides, shift-click, screen, block faces, glow), soul crystal (block, item, model, turn, bob, pulse, piston, break), the spawned entity types and the cage mark, saving. Files: src/{cage,forge,spawn_rules}.rs, hooks/src/{cage,cage_look,crystal,forge,forge_glyphs,forge_screen,spawned_mobs}.rs, content for those blocks and entities, the matching contract files.

Look closely at:
- crystal.png and the crystal's model, turning and pulse: no tool compares them.
- fill() in hooks/src/cage.rs must read redstone when a cage is filled and when a neighbour changes; a tier 5 cage filled under a signal makes no first wave.
- The spawn rules' numbers against the spec's table (they come from memory of 1.4.7; vanilla's classes are not in the archives). animals use the full light.
- The mooshroom's mushrooms, the smoke and flame, in cage_look.rs.
- Every hook checks its own namespace before it acts.

Decided already, not findings: the forge resets progress above a new input's time (the original hung); filling a filled cage destroys the first shard; a broken special cage drops a plain shard; stone bricks are not shift-clicked into the forge; the crystal item stands still; the slime has no clear outer cube (both Horizon gaps). Not in scope: the unregistered classes the spec lists, the NEI plugin.

## Resolution

### 2026-12-28T19:19:39Z · @parity-critic

Reported in the conductor's session. a: fail, 1 major (cage draws the special form), 8 minor; b: pass, 7 minor. Each finding is in an oxidized-shards-fix-* ticket or the spec (F6 today's furnace list, b4 drop position and b5 negative setting accepted).

## Comments

### 2026-12-28T19:20:17Z · @conductor

Closed by the conductor from the critic's report; the critic has no shell.
