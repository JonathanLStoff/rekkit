---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: openblocks-2-scaffold
closed: 2026-12-29
closed_by: conductor
---

# vacuumhopper: XP orb partly fitting in the tank: outline says removed, spec says kept

The outline attribute 'an XP orb fills its xpJuice tank ... (orb removed even when the tank takes only part)' matches the Java (TileEntityVacuumHopper.java:228-229: fill, then the orb is removed whatever the fill returned), but the spec hazard says 'a partly full tank takes only what fits; the orb keeps the points left over (decided: never lost)'. I wrote the contract to the spec's decided rule (orb of 90 points: tank 1700, orb kept with 5 points left, expect_entity experience_orb ==1). The outline and the spec must say the same thing; the policy decision should decide which, and the outline text must then be corrected.

## Resolution

### 2026-12-30T01:12:45Z · @conductor

The features text now says what was decided: the orb keeps the points that did not fit (the original loses them).
