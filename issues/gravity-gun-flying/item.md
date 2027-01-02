---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: gravity-gun-3-2
closed: 2026-12-28
closed_by: conductor
---

# gravity_gun: flying_block's PULLED_AGE, set_age and is_flying_block are never used

Without lib.rs's allow(dead_code), clippy -D warnings fails on these three only. Either the work that should call them is still open or they should go; then the allow can be dropped.

## Resolution

### 2026-12-28T19:44:48Z · @conductor

All three are called now; clippy is clean without the allow.
