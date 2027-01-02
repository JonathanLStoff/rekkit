---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:machines-autoanvil-anvil
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-autoanvil-data']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: autoanvil: anvil result as pure Rust

Pure Rust anvil_result(tool, modifier) -> output, level cost, modifier cost, from vanilla's rules of today (the repair share per material item, two items joined with their enchantments merged and the incompatible ones refused, an enchanted book as the modifier, the prior-work penalty on the level cost). Check each number against the current vanilla rules, not this Java. Done: unit tests for repair by material, two tools joined, enchanted book, prior work and an empty modifier pass.

Size: ~80k tokens.
Covers: autoanvil
Read first: spec autoanvil
Java: TileEntityAutoAnvil#repairItem
Files: mods/openblocks/src/machines/anvil.rs

## Comments

### 2026-12-30T22:41:43Z · @domain-builder

[domain-builder] done: anvil_result: material, two items joined, books, prior work, by the rules of today; compared with the engine's own anvil code, which a mod cannot call.
Files: mods/openblocks/src/machines/anvil.rs
Played on build native-050b304-64541d090d4b, whose machine sources were compared with the tree and are the same. Passed in aa2: 1/2/4/8 levels for repeated repairs, 39 paid and 40 refused, 3 of 64 diamonds used, two pickaxes, book on sword, two books, three refused combinations change nothing. TEST: cargo test pass (700), 12 of them for the anvil.

## Resolution

### 2026-12-30T22:41:43Z · @conductor

anvil_result: material, two items joined, books, prior work, by the rules of today; compared with the engine's own anvil code, which a mod cannot call.
