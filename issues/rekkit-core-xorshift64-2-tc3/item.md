---
created: 2026-12-27
updated: 2026-12-27
type: feature
status: open
priority: normal
epic: rekkit-core-3
labels:
- core
- for:thaumrust_3
---

# rekkit_core: XorShift64 with a small seed starts with floats of 0

XorShift64::new(3).unit() is exactly 0.0, because a small seed has not reached the top bits after one step. A mod that seeds from a small number (a key, a tick) gets a fixed first chance roll. Mixing the seed in new() would fix it, but would change the sequences existing tests rely on.
