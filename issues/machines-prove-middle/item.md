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

# machines: prove that the middle button turns the side selector back

In jjd5 the scenario's middle click arrived as a left one and chose a side, so that scenario failed at its last check. It now uses {"ctl": ["click-at", "373", "113", "middle"]}, NOT played.

## Comments

### 2026-12-31T03:53:59Z · @domain-builder-pro

[domain-builder-pro] done: The middle button turns the side selector back: the scenario passes as it stands
STATUS done. "the right button turns the block in a tab and the middle button turns it back" (xpbottler) passed in ffc and ffk. Neither the scenario nor the code was changed. TEST: cargo test (domain crate) 870 pass; clippy of the domain crate clean, of the hooks crate one warning, not mine (crane/draw_line.rs:121, useless f64::from). DEFERRED: see above. CORE-NEEDS: none.

## Resolution

### 2026-12-31T03:54:00Z · @conductor

The middle button turns the side selector back: the scenario passes as it stands
