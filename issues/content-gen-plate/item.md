---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: icbm-3-code
---

# content-gen: plate shape writes a cube model for glass_pressure_plate

content_gen block_model gives shape plate the cube parent; a plate needs the pressure_plate_up parent (or 1/16-tall elements) with the glass texture. Fix in scripts/content_gen.py or gen_base.py, not owned here.
