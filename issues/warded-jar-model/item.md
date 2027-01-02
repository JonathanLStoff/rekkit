---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-5
closed: 2026-12-28
closed_by: conductor
---

# warded_jar model names a texture that does not exist (warded_jar_all); use the jar.png sheet

mods/thaumrust_3/content/assets/thaumrust_3/models/block/warded_jar.json (content-author) puts thaumrust_3:block/warded_jar_all on every side. The original draws the jar from the model sheet jar.png, now at block/jar.png, so the model needs that texture with the original model's UVs. check-mods reports it missing for jar_of_essentia.

## Resolution

### 2026-12-28T06:33:29Z · @conductor

Now part of tc3-content-loose-2.
