---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: gravity-gun-3-2
---

# rekkit_hooks: give every mod the logger of gravrust_gun's logging.rs

All mods/*/hooks use the log crate the same way, so by reading their warnings are lost too. The module is small and could move to crates/rekkit_hooks, which is not mine to edit.
