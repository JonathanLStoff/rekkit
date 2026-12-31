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

# openblocks hooks: two clippy errors in world/cannon.rs:241 and gadgets/info_book_screen.rs:184

make hooks-cargo clippy --all-targets -- -D warnings fails on them (needless borrow; owned instance made for a comparison). Not this group's files.

## Resolution

### 2026-12-30T10:51:21Z · @conductor

hooks clippy is clean after the info book's last change, as its agent reports.
