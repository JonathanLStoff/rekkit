---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: write the mirror errands file with the world's saves (lib.rs: world_save_start, level_save)

hooks/src/lib.rs is outside this ticket's paths. If it calls a new magic_mirror_errands::save(host) (FILE.keep) from world_save_start and level_save, and the FILE.keep at the end of errands::tick goes, the file changes only when the chunks are saved. That narrows the windows in which a crash loses or doubles a stack in flight, and removes the fsync per crossing from the tick. Regions save asynchronously after world_save_start in an autosave, so check that case, and that a clean stop still writes the last state.

## Resolution

### 2026-12-29T07:38:37Z · @conductor

Taken up in a tc3-late-* or tc3-recheck-* ticket.
