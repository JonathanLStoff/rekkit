---
created: 2026-12-26
updated: 2026-12-26
type: bug
status: open
priority: high
epic: industrialcraft-2
labels:
- mod:inrustrialcraft_2
- step:8
---

# BatBox takes energy by one side only (not reproduced)

Reported by the user. The original takes by five sides and gives by the front, the face with the dot (`TileEntityElectricBlock#acceptsEnergyFrom`, `#emitsEnergyTo`).

Not reproduced on mod 0.1.2, Horizon nightly-2026-12-25-0342a42, with rustpower_2, buildrust and equivalent_rust_2 loaded: 432 of 432 side and facing pairs right (BatBox, MFE, MFSU; fed by a box, a generator, a generator through copper cable; and giving). Boxes placed by hand facing north, south, east and west, five sources at once, and a chunk reload were right too.

Needed from the user: the mod and Horizon version, what fed the box (which cable or machine), and which side worked.

To fix in any case: `planning/mods/inrustrialcraft_2.contract/batbox.json` says `"role": "consumer"`; it is a `storage`, as are mfe and mfsu if theirs say the same. The one side test tries two sides of one facing: give all three the `sides` proof.
