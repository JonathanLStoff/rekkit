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

# thaumrust_3: contract notes of warded_jar say 'no light', the Java gives light 9

BlockJar constructor line 18 `this.a(0.66F)` reads as setLightValue (0.66 x 15 = 9); content already has light 9, which looks right. Correct the notes in planning/mods/thaumrust_3.contract/warded_jar.json.

## Resolution

### 2026-12-28T14:51:53Z · @conductor

Done since, or the same as another issue or ticket (tc3-format, tc3-content-loose-3, tc3-models-c, tc3-recipes-rest).
