---
created: 2026-12-29
updated: 2026-12-29
type: feature
status: deferred
priority: normal
epic: thaumcraft-3
---

# thaumrust_3: one sparkle colour table instead of two

tc::crystal_cluster::sparkle_color repeats colours 0 to 4 of the private particle_light::color, because particle_light.rs was not in this ticket's owned files. Making particle_light::add_sparkle public and calling it with size 1, gravity 0 and 3 frame ticks would remove sparkle_color, sparkle_data and SPARKLE_FRAME_TICKS.
