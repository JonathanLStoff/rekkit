---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: blood-magic-3
---

# Bound tools and energy weapons keep one look while active

The item files I read (bound_blade.json, energy_blaster.json) are plain models, so bound_tools::set_look selects nothing; the original has _activated icons. art/gen_sigils_active.py shows the shape.
