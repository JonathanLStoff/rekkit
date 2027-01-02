---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: render_starfield.rs tests call a missing linked_facing

mods/thaumrust_3/hooks/src/glue/blocks/render_starfield.rs:400-402 (seen while another ticket may still have been editing it): the hooks crate does not build with --all-targets, so its tests cannot run.

## Resolution

### 2026-12-28T07:35:06Z · @conductor

Done since, or the same as another issue or ticket (tc3-content-loose-2, tc3-models-a, tc3-models-b, tc3-fixes-a).
