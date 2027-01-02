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

# openblocks: replay the big button's screen scenarios after its panel moved

bigbutton_screen.rs now draws through base/panel.rs. The numbers are the same, but its screen was not looked at again.

## Resolution

### 2026-12-30T07:39:38Z · @conductor

Screen looked at again after the panel moved (bb3): right. Its two drop scenarios, never played before, pass (bb1).
