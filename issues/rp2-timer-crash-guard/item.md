---
created: 2026-12-25
updated: 2026-12-25
type: task
status: open
priority: normal
epic: rekkit-core-3
labels:
- for:rustpower_2
---

# RP2 classic bug policy: uncapped 1-tick timers with crash/recursion guard

## Description

Per planning/classic-bug-policy.md: keep RustPower 2 1-tick Timers and rapid redstone loops uncapped like original, but enforce an internal recursion/per-tick iteration guard so pathological logic loops can never crash or hang the game.
