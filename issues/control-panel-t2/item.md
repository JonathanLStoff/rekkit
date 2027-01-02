---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: icbm-3-code
---

# control panel t2: detonation height field is shown but the Java forces target y to 0 below tier 3 (packet 2 quirk), so the field always stores 0

planning/mods/icbm.parts/launchers.md:74 and :86 say y is zeroed below tier index 2; the spec at :89-91 shows a Y field at tier 2. The contract scenarios should say which behaviour the game must show; the port currently zeroes y at t1 and t2.
