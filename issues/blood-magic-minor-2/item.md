---
created: 2026-12-30
updated: 2026-12-30
type: bug
status: open
priority: normal
epic: blood-magic-3
---

# blood_rust: minor_demon_grunt_guardian_fire is not fire immune

stats.rs grunt() sets fire_immune false; the original's guardian is immune. Use the same `Demon { fire_immune: true, ..grunt(..) }` form as the fire grunt.
