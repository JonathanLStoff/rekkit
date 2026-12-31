# mystcraft: other_b2 (age symbols and modifiers, celestial, sky, environment)

Read from the Java in pass 1: the 8 modifier classes, the sun, moon, stars, sky-background, cloud colour, rainbow and environment symbol classes (registerLogic, instabilityModifier), and the rarity and poem-word tables (SymbolRarityData, SymbolPoemData).

Read in pass 2 (this revision): the celestial drawing code (sun, moon, star field, rainbow), the sunset and horizon renderer, the sky, fog and cloud colour symbols and the age controller that combines them, the gradient and colour modifiers, the horizon-colour modifier, the block descriptor and its push and pick code, the no-sea and block modifiers, and the instability constants (InstabilityData).

Not read in pass 2: the drawing of the sun and moon textures' own pixels (they are the texture files, see the asset task), the star-brightness and rain fade calls (engine calls, taken as given), the rest of the rainbow hue function after its first sector (the sector 0 to 4 values are read), and the code that enforces the first-3 rule for env instability (taken from planning/classic-bug-policy.md 16 and the symbol classes). Effects of env symbols (lightning, meteors, scorch, explosions, extra ticks) are outside this part and stay follow-ups.

Symbols already covered by other parts: weather (other2_a), biome symbols and controllers (biome_gen), dense ores and crystals (ore_gen), caves, dungeons (structure_gen).

## Shared rules

- Modifiers pass a value to the next symbol of the same kind through the age controller under the keys "phase", "angle", "wavelength", "gradient", "color", "sunset", "blocklist". Each modifier pops what it works on and pushes its own value. A modifier with no previous value uses its own starting value. No modifier is an error.
- Averaging for angle and phase: new = (own start + previous) / 2, after first adding the full cycle to the start when the previous value is at least start + half a cycle (so the average goes the short way round). Then a value at or past the cycle end is reduced by one cycle.
- Colour averaging (colour modifiers): each channel new = (previous + own) / 2. With no previous colour the own colour is pushed as is.
- Day fraction: time is world ticks. One day = 24000 ticks.

## Systems

### Modifiers (angle, phase, wavelength)
- mod_north: angle start 0. Pop angle; if none, push 0. Otherwise average (0 with wrap rule) with the previous angle; reduce past 360. Consumes angle.
- mod_south: angle start 180, same averaging, wrap at 360. Consumes angle.
- mod_west: angle start 270, same averaging, wrap at 360. Consumes angle.
- mod_noon: phase start 0.5, averaged with previous phase. Consumes phase.
- mod_rising: phase start 0.25; if previous is at least 0.75, add 1 before averaging; reduce to below 1 after. Consumes phase.
- mod_setting: phase start 0.75; wraps down past 0.25 (mirror of mod_rising; the exact threshold lines were not re-read in pass 2, pass 1 values stand). Consumes phase.
- mod_zero: wavelength start 0, averaged with previous wavelength (so it halves a previous period each time). Consumes wavelength.
- no_sea: pushes the block descriptor for air (block 0) with the usable tag SEA. Consumes nothing. Effect: the sea fill block the age would use is air.
- mod_color (eight colour modifiers: Red 1,0,0; Yellow 1,1,0; Green 0,1,0; Cyan 0,1,1; Blue 0,0,1; Magenta 1,0,1; Black 0,0,0; White 1,1,1): rarity 0.98. Averages the colour as above. Consumes color, pushes color.
- mod_gradient: pops gradient (or starts a new one) and wavelength as a factor (default 1.0); pushes the popped colour onto the gradient with interval factor × 12000 ticks; pushes gradient. Consumes gradient, wavelength, color. A missing colour adds nothing.
- mod_horizon_colour (sunset colour): pops gradient and sunset. If the gradient has no colours, it takes the popped colour. Appends the gradient's colours (with their intervals) to the sunset gradient (or a new one) and pushes that as sunset with weight 0. Consumes gradient, sunset, color.
- mod_block (one per block in the block list): pushes its own block descriptor (see Block descriptor below). Consumes nothing.

### Block descriptor (block list push and pick)
- A descriptor has: block id (short), metadata (byte), instability factor (int, default 0), and a set of usable tags: TERRAIN, SOLID, STRUCTURE, SEA, FLUID, and BLOCK (any; always true).
- Push: append the descriptor to the "blocklist" list; the list's dangling counter rises by 50.
- Pick by type: walk the list in order and take the first descriptor whose tag for the requested type is set (BLOCK always matches). Remove it, and lower the dangling counter by 50. If none matches, no block is returned.
- The mod-material modifier and no_sea both push through this. Pick order is first-pushed, first-matched.

### Celestial period (shared by sun, moon and stars)
- Inputs: period P (ticks, from the wavelength), angle, phase offset.
- Sun and moon: P = wavelength × 24000 ticks. Stars: P = wavelength × 240000 ticks.
- Random defaults (seeded from the age seed, drawn in this order when the value is missing): wavelength = 1.8 × r + 0.2 (r uniform 0 to 1); angle = r × 360; phase = r (uniform 0 to 1). When P = 0 and phase is missing, phase = r / 2 + 0.25.
- Stored angle = −angle (degrees, rotation about the vertical axis). Stored offset = phase − 0.5 (sun and moon); stars use offset 0.
- Position for a given world time t (ticks) and partial tick p (0 to 1): if P = 0, position = offset. Else i = t mod P (integer), f = (i + p) / P + offset; if f < 0 add 1; if f > 1 subtract 1; then smooth: s = 1 − (cos(π f) + 1) / 2; position = f + (s − f) / 3. The result is a fraction of a turn (0 to 1); the object's rotation about the horizontal axis is position × 360 degrees.

### Sun (sun_normal)
- Pops wavelength, angle, phase, sunset. Rarity 0.92, instability 0.
- Drawn as a flat square in the sky at height 100, half size 30 (60 wide), texture: the sun texture (full image). Colour white, alpha = 1 − rain fade. Rotation: angle about the vertical axis, then position × 360 about the horizontal axis.
- The sunset band is drawn with it (see Sunset and horizon below), alpha factor 1.0.

### Dark sun (sun_dark): no sun drawn, consumes nothing, rarity 0.73. Keeps the sunrise timing as pass 1 recorded it (no drawn body).

### Moon (moon_normal)
- Pops wavelength, angle, phase, sunset. Rarity 0.93, instability 0.
- Drawn as a flat square at height 100, half size 20 (40 wide). Texture: a 4 by 2 atlas of 8 phases. Phase index p = (t / P) mod 8 (integer division), with P from the wavelength (P = 0 gives index 0). Column = p mod 4, row = (p / 4) mod 2. UV: u from column/4 to (column+1)/4; v from row/2 to (row+1)/2. Same rotations and rain fade as the sun.
- Sunset band drawn only when a sunset gradient is present, with alpha factor 0.3.

### Dark moon (moon_dark): no moon, consumes nothing, rarity 0.78.

### Rainbow (rainbow)
- Pops angle (missing: random 0 to 360 from the seed). Stored angle = −angle. Rarity 0.73, instability 0. Consumes angle.
- Drawn as two arcs: rotate by the angle about the vertical axis, then 45 degrees about the horizontal axis; draw the arc; then rotate 180 about the horizontal axis and draw the arc again (a rainbow arc and its opposite).
- An arc: 50 strips, each 1.0 world unit apart across x. Strip k (0 to 49) spans x from k − 26 to k − 24 (two units wide, overlapping its neighbours). Its colour: hue = (k / 50) × 240 degrees; full saturation, value 200 of 255, alpha 0.5. The arc is a half circle of radius 100 in the plane through the view axis: for z from −100 to 100 in steps of 0.5, height y = sqrt(1 − (z/100)²) × 100. Each strip is a quad between z and z + 0.5 at those heights.
- Hue to colour: hue 0 is red, 60 yellow, 120 green, 180 cyan, 240 blue (the sector walk of the standard HSV conversion; the first five sectors were read). Rain fade is computed for the rainbow but not applied in its drawing, so it does not fade in rain. Keep that as read; a rain fade is a follow-up if the playtest asks for it.

### Stars (stars_normal)
- Pops wavelength, angle, gradient, color. If the gradient is missing, a new one; if it has no colour, it takes the popped colour; if still none, white (1,1,1). Rarity 0.95, instability 0.
- Period P = wavelength × 240000, offset 0 (see Celestial period). The field is drawn with the same rotations as the sun, and its brightness = engine star brightness × (1 − rain fade).
- Colour each frame = gradient colour at world time t (full colour, alpha = brightness).
- Star field from the seed: 1500 candidate directions; each is a random point in the cube −1..1 on each axis; keep it when its squared length is between 0.01 and 1 (about half survive, roughly 785 stars). Normalise, place at distance 100. Size r = 0.15 + 0.1 × random. A random roll angle orients the square. Each star is a quad of half size r.

### Dark stars (stars_dark): no stars, consumes nothing, rarity 0.64.

### End sky (stars_end_sky)
- Pops gradient, color. Default dark grey (0.156 each) if neither. Rarity 0.26. Pushes the sky background, sets horizon to 0, turns off horizon drawing and void drawing.
- Sky background: a cube of half size 100 around the player, six faces, texture: the tunnel texture tiled 16 times per face. Colour each frame = gradient colour at time t, packed as 0 to 255 per channel (truncated), drawn with depth writes off and normal alpha blend.

### Cloud colour (color_cloud)
- Pops gradient, color; default white. Rarity 1.0. Cloud colour = gradient colour at world time t (no other factor).

### Sky colour (color_sky and color_sky_night)
- Day sky (color_sky): pops gradient (or takes the popped colour), default white. Value = gradient(t) × alpha, where alpha = clamp(2 × cos(2π × c) + 0.5, 0, 1) and c is the day fraction the engine passes.
- Night sky (color_sky_night): same gradient, value = gradient(t) × (1 − alpha) with the same alpha. Default is the popped colour, then white.
- Several sky providers combine by folding: the first value is taken; each next value is averaged in per channel (new = (old + next) / 2), so the last provider weighs one half.

### Fog colour (color_fog)
- Pops gradient, color; default (0.7529412, 0.8470588, 1.0). Fog colour = gradient colour at world time t. Several providers fold as for sky.

### Sunset and horizon (used by sun and moon)
- Band: with c the day fraction, x = cos(2π c). The band is drawn where |x| ≤ 0.4. Let u = (x / 0.4) × 0.5 + 0.5 (0 to 1 across the band). Alpha a = (1 − (1 − sin(π u)) × 0.99)². Multiply by the factor (sun 1.0, moon 0.3).
- Colour: the sunset gradient (the object's own, else the age's sunset) gives colour = gradient(t) when it has colours. With no gradient, the default colour is R = 0.3 u + 0.7, G = 0.7 u² + 0.2, B = 0.2.
- Shape: a triangle fan centred at (0, 100, 0) with the band colour at alpha a; 17 rim points at angle θ = k × 2π / 16 (k 0 to 16), at x = 120 sin θ, y = 120 cos θ... the rim point is (120 sin θ, 120 cos θ, −40 × a × cos θ) with alpha 0 (the depth term is as read). Rotation: 90 degrees about the horizontal x axis; 180 about the depth axis when sin(2π c) < 0; then −angle about the depth axis.
- Grayscale option (engine setting): when on, red becomes 0.30 R + 0.59 G + 0.11 B, green 0.30 R + 0.70 G, blue 0.30 R + 0.70 B. This is an engine option, not a symbol rule.

### Environment (instability-driven effects)
- env_accel: instability cost +250 flat (symbol.accelerated). Rarity 0.35. Effect: extra random ticks on chunks.
- env_explosions: rarity 0.46; instability −25 for the first 3 of its kind, 0 after (−50 / 2). Effect: random small explosions.
- env_lightning: rarity 0.42; instability −25 for the first 3, 0 after (−75 / 3). Consumes gradient, color. With a gradient or colour, the bolts take that colour.
- env_meteor: rarity 0.07; instability −125 for the first 3, 0 after (−375 / 3).
- env_scorch: rarity 0.4; instability −75 for the first 3, 0 after (−150 / 2).

### Instability constants (InstabilityData, read)
- Symbol costs: accelerated 250; dense ores 600; charged (lightning) −25; meteors −125; explosion −25; scorched −75.
- Per-effect stability: blindness 250, confusion 75, crumble 250, decay black 500, decay blue/green/purple/red 300 each, decay white 750, enemy regeneration 75, erosion 100, explosion 50, fatigue 125, hunger 150, lightning 75, meteors 375, poison 150, scorched 150, slow 75, weakness 75, volcano 225.
- Per-effect minimum threshold (where the effect's instability counts): blindness 375, confusion 300, crumble 500, decay black 700, decay blue/green/purple/red 400 each, decay white 1000, erosion 300, explosion 300, hunger 150, meteors 525, poison 150, scorched 225, volcano 375. No minimum (null): enemy regeneration, fatigue, lightning, slow, weakness.
- Missing-part values: sun 25, moon 25, biome 25, controller 50. The extra values are ×4: sun 100, moon 100, biome 100, controller 200. Where these apply in the score was not read in this pass (the score code is in the instability providers part).

## Decisions
- Instability for env symbols keeps the original's rule: full value for the first 3 of the same symbol in an age, 0 after (planning/classic-bug-policy.md 16). env_accel is a flat +250.
- Symbol ids are the registry names in snake_case.
- A modifier with no prior value uses its own starting value; no modifier is an error.
- Gradient colours with a null colour add nothing; an empty gradient in use falls back to the default colour of its symbol (no crash).
- Sun, moon and stars use the same period function; the stars period is ten times longer.
- Rain fade on the rainbow is not applied (as read). Moon sunset band draws only with a gradient (as read).
- Modifiers and celestial symbols are not block or item contracts; they get no block contract tickets.
