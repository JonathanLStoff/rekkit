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

# gravity_gun: put both guns in the vanilla Tools and Utilities tab, normal gun first

The spec and Java (CommonProxy#initModPart, a(tj.i)) use Tools and Utilities. The mod has a separate tab instead, data/gravity_gun/horizon/creative_tab/gravity_gun.json (content-gen's kind of file). The hook build_creative_mode_tab_contents or edit_creative_mode_tab_contents looks like the way, which is native code; then drop the own tab and its lang key, and keep content-gen from writing them again.

## Resolution

### 2026-12-28T17:30:16Z · @conductor

Decided: the mod keeps its own creative tab, as every port does and as the harness checks; not a defect.
