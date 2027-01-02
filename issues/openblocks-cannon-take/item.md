---
created: 2026-12-29
updated: 2026-12-30
type: feature
status: done
priority: normal
epic: openblocks-3-code
closed: 2026-12-30
closed_by: conductor
---

# openblocks cannon: take the pointer (base::pointer::takes_pointer) and play the pointer's three scenarios

The cannon is the only IPointable. When it exists it must implement Pointable, call takes_pointer (then remove the #[allow(dead_code)] on it in hooks/src/base/pointer.rs), and pointer.json's level 2 and 3 scenarios must be played with try.py --drawn: until then the pointer's use is unproven in the game.

## Resolution

### 2026-12-30T22:05:47Z · @conductor

world/cannon.rs calls takes_pointer and the allow(dead_code) is gone; the pointer scenarios were played drawn with the cannon (commit of the world group).
