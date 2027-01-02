---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: mystcraft-3-code
labels:
- key:other_b2-colour-sky-fog
- mod:mystcraft
- role:domain-builder
- step:3
- ticket
blocked_by: ['@mystcraft-sky-symbols', '@mystcraft-contracts-colour', '@mystcraft-contracts-colour-2', '@mystcraft-contracts-zero', '@mystcraft-contracts-zero-2']
---

# mystcraft: Colour symbols: colour and gradient modifiers, sunset colour, sky, night sky and fog colour

Implement the colour gradient (segments with intervals in ticks, default 12000; time wraps at the total length; linear blend between neighbours; one colour is constant), the eight colour modifiers (per-channel average with the previous colour), the gradient modifier, the sunset colour modifier, sky colour (gradient times clamp(2 cos(2 pi c) + 0.5, 0, 1)), night sky (the complement), fog colour (gradient), and the block descriptor push and first-match pick. Multiple providers fold by pairwise averaging. Done: level 4 scenarios at gradient times 0, mid-segment and wrap; sky value at day fraction 0, 0.25, 0.5, 0.75; block pick returns the first matching tag and removes it.

Size: ~100k tokens.
Covers: age_symbols, color_modifiers, color_sunset, color_sky, color_sky_night, color_fog, block_descriptor_push
Read first: spec 2. Systems
Java: ModifierColor#registerLogic, ModifierGradient#registerLogic, ModifierHorizonColor#registerLogic, ColorGradient#getColor, symbol_SkyColor#getSkyColor, symbol_SkyColorNight#getSkyColor, BlockDescriptor#popBlockOfType
Files: mods/mystcraft/src/symbols/colour.rs
