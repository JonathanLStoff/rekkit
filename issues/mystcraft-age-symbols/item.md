---
created: 2026-12-31
updated: 2026-12-31
type: task
status: needs-info
priority: normal
epic: mystcraft-3-code
labels:
- key:other_b3-colour-horizon-lighting
- mod:mystcraft
- role:domain-builder
- step:3
- ticket
- needs-split
blocked_by: ['@mystcraft-contracts-hide', '@mystcraft-contracts-b-24', '@mystcraft-contracts-lighting', '@mystcraft-contracts-b-25', '@mystcraft-contracts-colour', '@mystcraft-contracts-colour-2']
---

# mystcraft: Age symbols: fog, sky, night sky, hide horizon, lighting

Register the seven symbols with the rarities and poem words in other_b3.md. Colour symbols take the gradient modifier, else one colour, with their fallbacks. Done: make contract-check clean for these ids; their level 3 and 4 scenarios pass.

Size: ~120k tokens.
Covers: color_fog, color_sky, color_sky_night, hide_horizon, lighting_normal, lighting_dark, lighting_bright
Read first: spec Age symbols
Java: symbol_FogColor#registerLogic, symbol_SkyColor#registerLogic, symbol_SkyColorNight#registerLogic, symbol_HideHorizon#registerLogic, symbol_LightingBright#registerLogic, symbol_LightingDark#registerLogic, symbol_LightingNormal#registerLogic
Files: mods/mystcraft/src/age_symbols/sky_light.rs

## Comments

### 2026-12-31T20:47:07Z · @domain-builder

[domain-builder] partial: hide_horizon (0.84, horizon 0, hides horizon and void) and lighting_normal/dark/bright rarities (0.93/0.81/0.75) match. color_sky 0.96, color_sky_night 0.92, color_fog 0.98 are registered in symbols/colour.rs and match. Lighting table formulas were not checked (live in age/, not read).
Files: mods/mystcraft/src/age_symbols/sky_light.rs
No edit made. Lighting table numbers (normal, dark halving, bright 0.25 floor) not verified. Colour gradient defaults were not compared. clippy -D warnings clean.

### 2026-12-31T20:47:07Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

### 2026-12-31T20:50:39Z · @domain-builder

[domain-builder] partial: sky_light.rs only sets Lighting::Normal/Dark/Bright. The brightness table (base curve, dark halving, bright 0.25 floor and level remap) is not implemented in any mystcraft src or hooks file, so lighting symbols do nothing in game.
Files: mods/mystcraft/src/age_symbols/sky_light.rs, mods/mystcraft/src/age/spec.rs
No formula mismatch to fix in sky_light.rs. Applying the table needs a light-level hook in hooks/ (not owned here) or an engine hook (horizon gap). Not seen in game.

### 2026-12-31T20:50:39Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

### 2026-12-31T20:56:27Z · @conductor

Lighting bright/dark/normal is stored in the age but nothing reads it: a player sees no difference. Needs a hook that applies the light table.

### 2026-12-31T21:04:07Z · @worker

[worker] blocked: Lighting symbols (lighting_normal, lighting_dark, lighting_bright) store Lighting on the age but nothing reads it. No engine hook sets brightness per level: the dimension type's ambient_light is fixed when register_dimension runs at startup, and the age slots are shared and rebound, so per-age values cannot be set; no client hook alters the lightmap table (only darkness_scale and night_vision_scale exist).
Searched hook-find for: ambient light, dimension type, brightness, lightmap, environment attribute, register_dimension, sky colour, ambient, DimensionSettings, gamma, light level. Found horizon/crates/horizon-client/src/game/modding/native_dimensions.rs (ambient_light set once from DimensionSettings). Spec formulas in spec lighting table (lines 1102-1110) are ready to implement once a hook exists.
