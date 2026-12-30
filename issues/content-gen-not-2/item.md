---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: soul-shards-3-2
---

# content_gen: do not generate a textured box model for a code-drawn block

make content-gen NAME=soul_crystal wrote a cube model with soul_shards:block/soul_crystal on six faces; it had to be replaced by hand with the particle-only model. I did not rerun it afterwards, so whether a rerun keeps the hand-written model is untested.
