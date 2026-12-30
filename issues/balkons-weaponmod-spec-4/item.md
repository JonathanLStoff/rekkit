---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: balkons-weaponmod-2-2
---

# balkons_weaponmod spec, flail 'Tether' (lines 383-391): swing end is wrong

The -0.5 turn at 2.5 to 3 blocks never shows: the same call then sets motion to offset * 0.2 * distance. Beyond 3 the ball is put at the point but the swing does NOT end, it flies on. The point's 2 blocks shrink with cos(pitch). The pull runs every tick except the one after a landing, and once more (first) when the ball is over 3 from its owner.
