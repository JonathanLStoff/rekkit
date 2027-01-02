---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:xp-juice
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-scaffold-openblocks']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: xpjuice: the fluid, the 20 mB per point conversion, its declaration

Pure Rust in liquid_xp.rs: mB per point 20 (the features setting xpToLiquidRatio), liquid_to_xp = mB / 20 rounded down, xp_to_liquid = points x 20, level_to_liquid for a level's points, XP_PER_BOTTLE = 8. Unit tests: every conversion rounds down; a round trip fluid -> XP -> fluid never returns more than it took. xpjuice.rs declares the fluid (declare_fluid, tank-only, no world block, luminosity 10, density 800, viscosity 1500, still and flowing textures, uncoloured). Hooks in hooks/src/xp/xpjuice.rs. No contract: the fluid is a feature; the tank, drain and shower scenarios cover it. Done: unit tests written and the declaration in place for the tank, drain and shower tickets.

Size: ~50k tokens.
Covers: xpjuice, xp_juice, liquid_xp_conversion
Read first: spec Overview of the fluid
Java: OpenBlocks#preInit, LiquidXpUtils#liquidToXpRatio, LiquidXpUtils#xpToLiquidRatio, LiquidXpUtils#getLiquidForLevel
Files: mods/openblocks/src/xp/liquid_xp.rs, mods/openblocks/src/xp/xpjuice.rs, mods/openblocks/hooks/src/xp/xpjuice.rs

## Comments

### 2026-12-30T06:42:54Z · @domain-builder

[domain-builder] partial: XP juice is declared and tanks and buckets carry it; its light and its look in a tank are not checked.
Files: mods/openblocks/src/xp/liquid_xp.rs, mods/openblocks/src/xp/xpjuice.rs, mods/openblocks/hooks/src/xp/xpjuice.rs, mods/openblocks/content/data/openblocks/horizon/fluid/xpjuice.json
STATUS: partial
TEST: cargo test (xp) 37 passed, clippy clean. In the game buckets fill tanks with it and it saves as FluidName xpjuice.
LEFT: Stopped by the token budget (3.06M billed), not by a finished check. Play the light 10 of a filled tank (no scenario covers it) and look at the fluid's picture.
DEFERRED: density 800 and viscosity 1500 have no place in a tank-only fluid.
SHARED FILES: en_us.json needs "fluid_type.openblocks.xpjuice": "Liquid XP".
HOW FOR XPDRAIN AND XPSHOWER: game.fill_fluid(pos, None, xpjuice::ID, mb, true) and game.drain_fluid(pos, side, mb, true), with false to only ask.
CORE-NEEDS: none

### 2026-12-30T08:02:01Z · @domain-builder

[domain-builder] done: Liquid XP exists as a fluid under both the new id and the original name, with light 10, and has its name in the game.
Files: mods/openblocks/src/xp/xpjuice.rs, mods/openblocks/hooks/src/xp/xpjuice.rs, mods/openblocks/content/data/openblocks/horizon/fluid/xpjuice.json
Final build native-050b304-44a6e270342f (run xpO, 10 of 10, a selection); most scenarios ran on native-050b304-4a15cafebbb9 (xpI, xpJ, and xpK to xpN with the corrected loot table). Between those builds only formatting and the handling of one ignored result in tank.rs changed. It has no contract file, so nothing is counted here. It was played through the others: the original's name 'xpjuice' is read and written in the tank, a full tank lights 10 at its own place (xpG, after a reload) and 9 beside it (xpH, xpO), and its name shows as 'Liquid XP' (xpL). LEFT OUT: The original's density (800) and viscosity (1500): I found no field for them in the two engine files I searched. ONLY A PERSON CAN JUDGE: Nothing. SHARED FILES: none. TEST: cargo test --manifest-path mods/openblocks/Cargo.toml: 196 passed. cargo clippy --all-targets -- -D warnings: clean. make hooks-cargo: 18 passed. make check-mods MOD=openblocks: OK. DEFERRED: density and viscosity, see above. CORE-NEEDS: none

## Resolution

### 2026-12-30T08:02:01Z · @conductor

Liquid XP exists as a fluid under both the new id and the original name, with light 10, and has its name in the game.
