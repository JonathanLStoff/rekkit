---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: warded_jar model should use block/jar, with the jar's real shape and UVs

models/block/warded_jar.json names thaumrust_3:block/warded_jar_all, which does not exist; the original's jar.png is already in the mod as thaumrust_3:block/jar (64x32 model sheet). Renaming alone is not enough: the model is one box with no uv and no lid. The original (ModelJar) has a body 10x12x10 at uv 0,0 and a lid 6x2x6 at uv 0,24. item jar_of_essentia inherits the model. Owner: content-author.

## Resolution

### 2026-12-28T14:51:53Z · @conductor

Now part of tc3-models-c.
