---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: tooling-test-writers
---

# tooling: check-mods should fail on a model that names a missing texture

make check-mods passed while the five generated marker models named thaumrust_3:block/<colour>_marker_all, textures that are not in textures/block (only marker.png and marker_colour.png are).
