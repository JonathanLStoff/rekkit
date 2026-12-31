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

# thaumrust_3: spec and warded_jar.json notes say an empty hand wobbles the warded jar

planning/mods/thaumrust_3.md:595 ('Right-click with an empty hand only wobbles it') and the notes in planning/mods/thaumrust_3.contract/warded_jar.json:17 ('An empty hand only wobbles it') are wrong: BlockJar.java:138-183 has the sound and wobble inside `if (te instanceof TileJarBrain)`. For a TileJarFillable the click only returns true (:185).

## Resolution

### 2026-12-28T23:28:24Z · @conductor

Settled 2026-12-28: fixed in the code or the contract and replayed, or a duplicate of another open issue.
