---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: icbm-3-code
---

# rustbm: confirm help listing order matches the Java register order

terminal.rs lists help in spec-table order (get, access, users, destroy); the CommandRegistry register calls were not in the brief. The contract scenario for help will catch a mismatch.
