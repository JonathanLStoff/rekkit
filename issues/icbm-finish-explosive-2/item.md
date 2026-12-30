---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: icbm-3-code
---

# rustbm: finish the explosive hooks clippy error and re-check

struct Explosive(Kind) field is unused in glue/explosive.rs; make it a unit struct. Fixes clippy -D warnings for the hooks crate.
