---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: gravity-gun-3-2
---

# make hook-show does not give a hook's event fields, and names a file missing from worktrees

hook-show NAME=item_model_property prints an empty argument list, and NAME=ItemModelPropertyEvent finds no type. The path it prints under horizon/ does not exist in this worktree, so the declaration's notes with the event's use had to be read from the main checkout. Printing the #[notes] text or the event's fields would avoid that.
