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
- needs-split
blocked_by: ['@mystcraft-age-modifiers', '@mystcraft-contracts-stars', '@mystcraft-contracts-stars-2', '@mystcraft-contracts-zero', '@mystcraft-contracts-zero-2']
---

# mystcraft: Sky symbols: stars, dark stars, end sky, cloud colour

Register the star field, dark stars, end sky and cloud-colour symbols with their rarity and poem words. Stars: period = wavelength x 240000 ticks, about 785 seeded stars at distance 100, colour = gradient at time, white by default. End sky: default grey 0.156, horizon 0, horizon and void not drawn. Cloud colour: gradient at time, white by default. Done: level 3 and 4 scenarios pass.

Size: ~110k tokens.
Covers: age_symbols, stars_normal, stars_dark, stars_end_sky, color_cloud
Read first: spec 2. Systems
Java: StarsNormal#registerLogic, StarsNormal#renderStars, StarsDark#registerLogic, StarsEndSky#registerLogic, symbol_CloudColor#registerLogic
Files: mods/mystcraft/src/symbols/sky.rs

## Comments

### 2026-12-31T21:08:41Z · @domain-builder

[domain-builder] partial: Stars field rebuilt to brief (1500 candidates, 0.01..1 squared length, distance 100, colour from gradient). End sky values (grey 0.156, horizon 0, hidden horizon and void) and cloud colour rarity 1.0 match brief; no code change for those.
Files: mods/mystcraft/src/client/render_sky.rs
End sky background is set in spec but nothing draws the 100 half-size tunnel cube; star period x240000 and rotation not applied (stars static, brightness by night fade).

### 2026-12-31T21:08:41Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.
