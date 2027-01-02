---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: icbm-3-code
---

# rustbm: turret.rs lacks gun constants (detect range, cooldown, request, aim tolerance)

The spec's gun turret section sets getDetectRange 15+10 per capacity upgrade, cooldown 5, request 10 W and the 10 degree aim test. turret.rs has none of them, so they now live in sentry/targeting.rs; move them to turret.rs if the owner of turret.rs wants them there.
