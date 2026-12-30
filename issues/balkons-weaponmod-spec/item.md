---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: balkons-weaponmod-2-2
---

# balkons_weaponmod spec: a hand-shot dart's speed is 3.0 * f, not 1.5 * f or 2.0 * draw

'Crossbow and blowgun' (561-567) says 1.5 * f. The blowgun passes 1.5 * f and the dart's constructor doubles it: 3.0 at full draw. 'Blowgun dart entity' (357-362) should say 2.0 * (1.5 * f) = 3.0 * f.
