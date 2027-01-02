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

# thaumrust_3 hooks: clippy with -D warnings fails outside mound.rs

92 errors in the lib when run, among them an unused result of level.pop_resource, AspectIcon::draw never used (client/aspect_icon.rs:49) and Side.tint_index never read (client/particle_bore.rs:197). Some may go once the open tickets are wired up.

## Resolution

### 2026-12-28T14:51:53Z · @conductor

Done since, or the same as another issue or ticket (tc3-format, tc3-content-loose-3, tc3-models-c, tc3-recipes-rest).
