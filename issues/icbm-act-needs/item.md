---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: icbm-3-code
---

# rustbm: Act needs a hurt result (or a Scene query) for invulnerable targets

fragment.rs treats every entity hit as a success and removes the fragment. The original bounces off an invulnerable target (motion *= -0.1, yaw/pitch += 180, air ticks reset). The glue must report back a refused hit.
