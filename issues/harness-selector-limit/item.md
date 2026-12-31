---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: thaumcraft-3-8
---

# harness: a selector with limit=1 gets a second distance

'plains village houses' and 'desert village houses' passed their wizard counts (10 and 7) and then failed at @e[..,distance=..300,..,limit=1], to which x, y, z, distance=..32 and sort=nearest were appended: 'Option distance isn't applicable here'. Either the harness leaves a selector with a distance alone or the scenario avoids limit=1.
