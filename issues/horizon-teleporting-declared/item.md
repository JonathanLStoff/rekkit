---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: gravity-gun
---

# horizon: teleporting a declared general entity to another level probably loses its attachments

/execute in <level> run tp goes through teleport_general_tree_across, whose doc says attachments are kept, but by reading only the row moves. A gravrust_gun:block would then be removed by its own tick with its contents. Needs a live test first: hold a chest with 5 diamonds, tp the gravrust_gun:block to the_nether, look for it there.
