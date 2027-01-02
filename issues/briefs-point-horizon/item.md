---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: soul-shards-3-2
---

# Briefs point at horizon/ files that a worktree does not have

The ticket names horizon/docs/modding/src/concepts/attachments.md, and make hook-show prints horizon/crates/... paths, but horizon/ is not checked out in this worktree, so neither can be opened. hook-show also cuts the declaration of finalize_spawn and level_spawn_mob before the last parameters and the return type; I took them from mods/rustpower_2/.horizon/sdk and the compiler confirmed them.
