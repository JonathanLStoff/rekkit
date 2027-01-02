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

# thaumrust_3: warded_jar block model names a texture that does not exist

models/block/warded_jar.json uses thaumrust_3:block/warded_jar_all, but textures/block has no such file and asset-map.json has no entry for jar.png. The model is also one box without the lid. The jar of essentia inherits this model, so it shows the missing texture until this is fixed.

## Resolution

### 2026-12-28T06:33:29Z · @conductor

Now part of tc3-tex-missing.
