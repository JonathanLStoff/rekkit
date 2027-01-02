---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:guide-shape-solids
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-scaffold-openblocks', '@openblocks-guide-builder-2', '@openblocks-guide-builder-3']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Guide shapes: cuboid, full cuboid, axes, planes, sphere, dome, cylinder (pure Rust, unit tests)

Write src/guide/shape_solids.rs as pure Rust with no engine types: from a box (-negX, -negY, -negZ) .. (posX, posY, posZ) both ends included, produce the cell list for Cuboid (8 corners and 12 edges), FullCuboid (plus 6 walls), Sphere (ellipsoid shell over all octants, centre (min+max)/2, radii (max-min)/2, +1 and skip-middle on an odd difference), Dome (the z >= 0 half of the sphere), Cylinder (ellipse shell in x and z over all quadrants, y from min to max), Axes (the three axis lines through the origin) and Planes (x = 0, y = 0, z = 0). Unique cells only. Unit tests: cell counts for small boxes checked by hand, symmetry under mirror in each axis for Sphere, Cylinder and Cuboid, Dome has no cell with z < 0, Axes and Planes lie on the origin's lines and planes. Do not add the module to any mod.rs (the scaffold declares it). Done: cargo unit tests for this file pass and contract-check is clean for the two guide contracts once the block exists.

Size: ~90k tokens.
Covers: guide_shapes
Read first: spec Shapes (`GuideShape`, 11 values; ordinal = the mode value), Regenerating the shape (both blocks; once per change on each side, never per frame)
Java: ShapeCuboidGenerator, ShapeSphereGenerator, ShapeCylinderGenerator, ShapeAxesGenerator, ShapePlanesGenerator, GeometryUtils
Files: mods/openblocks/src/guide/shape_solids.rs

## Comments

### 2026-12-30T13:16:09Z · @domain-builder

[domain-builder] done: Cuboid, full cuboid, sphere, dome, cylinder, axes and planes as pure cell generators, with the original's order (COORD_COMPARATOR) and 9 unit tests.
Files: mods/openblocks/src/guide/shape_solids.rs
TEST: cargo test -q --manifest-path mods/openblocks/Cargo.toml guide: pass (14 with the polygons). Default box (17 cells a side): cuboid 188, full cuboid 1538, axes 49, planes 817; 3x3x3 sphere 18, its dome 13, counted by hand. The comparator is in this file (`unique`). Kept from the original: the middle of the box is cut towards 0 (GeometryUtils 94-96), so with an odd sum below 0 (neg 3, pos 2) sphere and cylinder stand one cell off the box; a cuboid does not.

## Resolution

### 2026-12-30T13:16:09Z · @conductor

Cuboid, full cuboid, sphere, dome, cylinder, axes and planes as pure cell generators, with the original's order (COORD_COMPARATOR) and 9 unit tests.
