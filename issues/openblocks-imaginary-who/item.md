---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:imaginary-visibility-rule
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-scaffold-openblocks', '@openblocks-shared-content', '@openblocks-imaginary-block-3', '@openblocks-imaginary-block', '@openblocks-imaginary-block-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: imaginary: who sees what (pure rule)

Write the visibility rule as one pure Rust function in rule.rs: inputs the helmet (none, pencil glasses, crayon glasses with its colour, technicolor, serious, other helmet), the block (pencil or crayon, inverted, colour) and whether the entity is a player (non-players: everything false). Output visible, selectable, solid. Also view(): normal when selectable and solid, solid_only when solid only, ghost otherwise. Pencils are always solid for a player. Full table test: every cell of the 'Who sees what' table in imaginary.md (six block rows by five helmets) plus the non-player rows and the view mapping. Done: cargo unit test for rule.rs passes with the whole table; nothing else in this ticket reads or writes the world.

Size: ~60k tokens.
Covers: imaginary_visibility_rule
Read first: spec imaginary_visibility_rule, imaginary
Java: TileEntityImaginary#is, TileEntityImaginary.CollisionType#checkBlock
Files: mods/openblocks/src/imaginary/rule.rs

## Comments

### 2026-12-30T12:07:52Z · @domain-builder

[domain-builder] done: Who sees, selects and stands on an imaginary block: one pure function with its whole table tested.
Files: mods/openblocks/src/imaginary/rule.rs
TEST: cargo test: the table of six blocks by five helmets, everything that is no player, the three views. In the game: see openblocks-imaginary-what. DEFERRED: none.

## Resolution

### 2026-12-30T12:07:53Z · @conductor

Who sees, selects and stands on an imaginary block: one pure function with its whole table tested.
