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

# Contract crane_control: icon down/up scenario passes without the icon changing

Its two photos differ by the sneaking view alone; it must compare at one eye height and allow for the blinking texture

## Resolution

### 2026-12-31T02:02:17Z · @conductor

Rewritten: the scenario compares the arrows of the icon while the game is frozen, each arrow in its own region (crx6 passed; photos looked at).
