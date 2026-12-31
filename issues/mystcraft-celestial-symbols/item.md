---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: mystcraft-3-code
labels:
- key:other_b2-celestial-sun-moon
- mod:mystcraft
- role:domain-builder
- step:3
- ticket
blocked_by: ['@mystcraft-age-modifiers', '@mystcraft-contracts-sun', '@mystcraft-contracts-sun-2', '@mystcraft-contracts-zero', '@mystcraft-contracts-zero-2']
---

# mystcraft: Celestial symbols: sun, dark sun, moon, dark moon, rainbow

Register the sun, dark sun, moon, dark moon and rainbow symbols with their rarity and poem words and the modifiers each pops. Sun and moon: period = wavelength x 24000 ticks, the smoothed position curve, square of half size 30 (sun) or 20 (moon at 4 by 2 phase atlas, index = t / P mod 8). Rainbow: two 50-strip arcs of radius 100, hue 0 to 240 degrees, alpha 0.5, no rain fade. Done: level 3 and 4 scenarios pass; the sun and moon position and phase follow the popped values; the rainbow hue sweep and arc geometry match the spec numbers.

Size: ~120k tokens.
Covers: age_symbols, sun_normal, sun_dark, moon_normal, moon_dark, rainbow
Read first: spec 2. Systems
Java: SunNormal#registerLogic, SunNormal#getCelestialPeriod, MoonNormal#registerLogic, MoonNormal#getMoonPhase, MoonDark#registerLogic, symbol_DoodadRainbow#registerLogic, RenderRainbow#doRenderRainbow
Files: mods/mystcraft/src/symbols/celestial.rs
