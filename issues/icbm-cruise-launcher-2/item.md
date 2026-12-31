---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: icbm-3-code
---

# rustbm: cruise launcher break leaves its AIMS entry

launcher.rs AIMS keeps the target of a broken cruise launcher; a new one at the same cell overwrites it on its first tick, so only a stale value between the break and that tick is wrong. Remove it in the cruise launcher's pre_remove_side_effects if it matters.
