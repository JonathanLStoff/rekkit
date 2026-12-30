---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: blood-magic-2
---

# blood_magic: no taming with the weak blood orb

Java func_70085_c read for fallen_angel and bile_demon (the other six EntityDemon mobs not read for it): right-click with a weak blood orb while not angry uses one orb, always tames, makes it sit, heals to tamed max; owner right-click toggles sitting; food heals. Grunts isTameable() false. Port: no such interaction found in hooks/src
