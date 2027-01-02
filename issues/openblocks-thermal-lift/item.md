---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:glider-thermal
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-scaffold-openblocks', '@openblocks-config-table', '@openblocks-hangglider-hang', '@openblocks-hangglider-hang-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Thermal lift: noise, envelopes, rain and setting (pure Rust, unit tests)

Pure Rust: the noise value from a two-octave perlin on the world seed (sampled at x/20, z/20, divided by 4; the port's own perlin, reported as a difference from the vanilla one), the strong flag at 0.7, the height envelope (70, 110, 136, bonus 100 and its divisors), the day envelope on time mod 24000, the overworld-only rule, the rain rule (-0.5 in rain biomes, replacing the value, not when strong), and the setting (off gives 0). Unit tests for each envelope at its edges (69, 70, 110, 136, 236, 999, 1000, 11000, 12000), the strong and rain cases, and the setting off. Done: cargo test passes for thermal.rs; the level-3 scenarios of thermal_lift pass at their level.

Size: ~120k tokens.
Covers: thermal_lift
Read first: spec thermal lift, hang_glider
Java: EntityHangGlider#getNoise, EntityHangGlider#func_70071_h_
Files: mods/openblocks/src/glider/thermal.rs

## Comments

### 2026-12-30T15:06:04Z · @domain-builder

[domain-builder] done: Thermals: Java's random, the game's two-layer simplex noise seeded with the day of the year, height, day, rain and dimension rules, with unit tests
Files: mods/openblocks/src/glider/thermal.rs
The noise is vanilla 1.7.10's NoiseGeneratorPerlin(random, 2) written from the conductor's description (two simplex layers, three unused doubles before each table), not an own noise as the ticket said. Checked against Java: Random (known values of seeds 0 and 42); the simplex values themselves have no Java run to compare with, only bounds, smoothness and the table being a permutation. Day of the year is counted in UTC, the original uses the machine's own time zone. The setting off is in the hook: no air is read, the noise is 0. TEST: cargo test (mods/openblocks, all glider tests) pass, clippy -D warnings clean, contract-check names nothing of these features. CORE-NEEDS: none.

## Resolution

### 2026-12-30T15:06:05Z · @conductor

Thermals: Java's random, the game's two-layer simplex noise seeded with the day of the year, height, day, rain and dimension rules, with unit tests
