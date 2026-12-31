---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: mystcraft-3-code
labels:
- key:other_b2-celestial-sky
- mod:mystcraft
- role:domain-builder
- step:3
- ticket
blocked_by: ['@mystcraft-age-modifiers', '@mystcraft-contracts-stars', '@mystcraft-contracts-stars-2', '@mystcraft-contracts-zero', '@mystcraft-contracts-zero-2']
---

# mystcraft: Sky symbols: stars, dark stars, end sky, cloud colour

Register the star field, dark stars, end sky and cloud-colour symbols with their rarity and poem words. Stars: period = wavelength x 240000 ticks, about 785 seeded stars at distance 100, colour = gradient at time, white by default. End sky: default grey 0.156, horizon 0, horizon and void not drawn. Cloud colour: gradient at time, white by default. Done: level 3 and 4 scenarios pass.

Size: ~110k tokens.
Covers: age_symbols, stars_normal, stars_dark, stars_end_sky, color_cloud
Read first: spec 2. Systems
Java: StarsNormal#registerLogic, StarsNormal#renderStars, StarsDark#registerLogic, StarsEndSky#registerLogic, symbol_CloudColor#registerLogic
Files: mods/mystcraft/src/symbols/sky.rs
