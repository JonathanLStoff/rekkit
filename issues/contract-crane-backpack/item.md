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

# Contract crane_backpack: 'drawn on the player's back' passes with nothing drawn

It passed in run cr7 while draw_backpack.rs is a stub; the photo comparison needs a region or look that only the model changes

## Comments

### 2026-12-31T02:02:18Z · @conductor

Goes to the agent who draws the backpack: a stricter scenario.

## Resolution

### 2026-12-31T03:16:18Z · @conductor

Settled in be4e01b9b: the photo with the crane is compared with one of the same player without it; cc3e and cc3g passed, photos looked at.
