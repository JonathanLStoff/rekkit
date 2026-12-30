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

# magic_mirror: jar step sound

BlockMirror:17 uses JarStepSound("jar", 0.5, 2.0). The block uses minecraft:glass; sounds.json already has the thaumrust_3 event jar, which is not wired to the block.

## Resolution

### 2026-12-28T07:35:05Z · @conductor

Now part of tc3-models-a.
