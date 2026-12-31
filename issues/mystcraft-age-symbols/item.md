---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: mystcraft-3-code
labels:
- key:other_b3-colour-horizon-lighting
- mod:mystcraft
- role:domain-builder
- step:3
- ticket
blocked_by: ['@mystcraft-contracts-hide', '@mystcraft-contracts-b-24', '@mystcraft-contracts-lighting', '@mystcraft-contracts-b-25', '@mystcraft-contracts-colour', '@mystcraft-contracts-colour-2']
---

# mystcraft: Age symbols: fog, sky, night sky, hide horizon, lighting

Register the seven symbols with the rarities and poem words in other_b3.md. Colour symbols take the gradient modifier, else one colour, with their fallbacks. Done: make contract-check clean for these ids; their level 3 and 4 scenarios pass.

Size: ~120k tokens.
Covers: color_fog, color_sky, color_sky_night, hide_horizon, lighting_normal, lighting_dark, lighting_bright
Read first: spec Age symbols
Java: symbol_FogColor#registerLogic, symbol_SkyColor#registerLogic, symbol_SkyColorNight#registerLogic, symbol_HideHorizon#registerLogic, symbol_LightingBright#registerLogic, symbol_LightingDark#registerLogic, symbol_LightingNormal#registerLogic
Files: mods/mystcraft/src/age_symbols/sky_light.rs
