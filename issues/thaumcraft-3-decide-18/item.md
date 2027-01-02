---
created: 2026-12-28
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: decide whether a shift-click may put any item in the research table's notes and paper slots

ContainerResearchTable#b:55 merges into slots 0 to 6, and the 1.4.7 vanilla merge does not ask a slot what it accepts (from memory, rq is not in the decompiled folder). With the five item slots full, the original would put any item in slots 5 and 6; ours refuses it. Looks like an original bug: a person should choose.

## Resolution

### 2026-12-29T05:20:14Z · @conductor

Decided: keep ours. The notes and paper slots take only notes and paper; letting any item in there would copy a slip of the original's shift-click, not a feature.
