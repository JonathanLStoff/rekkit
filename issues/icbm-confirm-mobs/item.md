---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: icbm-3-code
---

# rustbm: confirm the Mobs-mode rule for players in the proximity detector against the Java

Spec wording puts a player in Mobs mode under the any-other-living-entity rule, which detects it when not inverted. If the Java has an else-if that skips players in mode 2, detector.rs catches() changes in one match arm.
