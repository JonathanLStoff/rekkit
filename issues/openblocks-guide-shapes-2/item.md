---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:guide-shape-polygons
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-scaffold-openblocks', '@openblocks-guide-builder-2', '@openblocks-guide-builder-3']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Guide shapes: triangle, pentagon, hexagon, octagon (pure Rust, unit tests)

Write src/guide/shape_polygons.rs as pure Rust: a regular polygon outline with 3, 5, 6 or 8 sides in x and z, its vertices rounded from the box's middle plus radius times cos and sin, extruded over y from min to max. Symmetry by side count (TwoFold for sides mod 4 is 2, FourFold, EightFold), the angle limit (PI, PI / 2, PI / 4) and the mirrored last point as the library's ShapeEquilateral2dGenerator does them. Unit tests: each polygon's cell count for a small box checked by hand, the outline is closed, the mirror symmetry the side count gives holds, and every cell lies inside the box. Do not add the module to any mod.rs (the scaffold declares it). Done: cargo unit tests for this file pass.

Size: ~60k tokens.
Covers: guide_shapes
Read first: spec Shapes (`GuideShape`, 11 values; ordinal = the mode value), Regenerating the shape (both blocks; once per change on each side, never per frame)
Java: ShapeEquilateral2dGenerator
Files: mods/openblocks/src/guide/shape_polygons.rs

## Comments

### 2026-12-30T13:16:05Z · @domain-builder

[domain-builder] done: Triangle, pentagon, hexagon and octagon outlines as pure cell generators with 5 unit tests.
Files: mods/openblocks/src/guide/shape_polygons.rs
TEST: cargo test -q --manifest-path mods/openblocks/Cargo.toml guide: pass. Counted by hand for a 9x1x9 box: 18, 20, 20, 24. Closed, symmetric as the side count gives, and inside the box for every half axis 2 to 20 with equal sides. The original mirrors around the guide, not around the middle of the box, and swaps x and z for the octagon: in a box with unlike sides an outline reaches past the shorter side. Kept, since it is what the original draws.

## Resolution

### 2026-12-30T13:16:06Z · @conductor

Triangle, pentagon, hexagon and octagon outlines as pure cell generators with 5 unit tests.
