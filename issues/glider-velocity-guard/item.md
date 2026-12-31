---
created: 2026-12-29
updated: 2026-12-29
type: feature
status: done
priority: normal
epic: open-blocks
closed: 2026-12-29
---

# Glider velocity guard: choose the cap for horizontal push and upward target (classic-bug policy rule 2)

The Java has no ceiling on the horizontal motion the glider adds per tick and no ceiling above on the vertical target; the policy asks for a safe guard. The value is not in the Java and is a decision for the conductor.

## Resolution

### 2026-12-29T22:48:50Z · @issuectl

Not a gap: a payload carries it (openblocks.names.md).

## Comments

### 2026-12-29T22:49:47Z · @conductor

Correct reason: no guard needed, the game's air drag (0.91) bounds the speed near 1.1 blocks a tick.
