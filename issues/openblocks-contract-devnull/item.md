---
created: 2026-12-30
updated: 2026-12-30
type: bug
status: fixed
priority: normal
epic: openblocks-3-code
closed: 2026-12-30
closed_by: conductor
---

# openblocks contract devnull: shift must be let go before the slots are clicked

With shift held, the click on slot 0 already moves the stack into /dev/null, and the click on slot 300 moves it back, as in the original. Five scenarios: opens the screen; takes a matching pickup whole; places on a stone face; in place of snow; larger than the free space. What is expected stays the same. After each {"ctl": ["screen"], "expect": "...container..."}, Paste: {"key": "shift", "action": "up"}, {"wait": 5} and drop the later {"key": "shift", "action": "up"}. Whole scenarios: target/fleet/scratch/dev_fixed.json.

## Resolution

### 2026-12-30T07:39:21Z · @conductor

Shift is let go before the slots are clicked; the five scenarios pass (gd2).
