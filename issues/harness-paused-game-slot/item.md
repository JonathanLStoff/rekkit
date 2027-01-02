---
created: 2026-12-30
updated: 2026-12-30
type: chore
reporter: conductor
status: open
priority: normal
---

# harness: a paused game held a game slot for hours

## Description

12-30: runs cs2d1 and fo21d pressed Escape with no screen open, which opens the pause menu; a paused single-player game stops ticking and the wait loop in scripts/qa/run_part.py retried 200 x 60 s. Changed in scripts/qa/run_part.py: an unfrozen wait whose server clock stands still for 120 s is reported as hung; key escape is skipped while the screen is playing. Neither change has been seen working in a run yet: confirm on the next drawn run, then close.
