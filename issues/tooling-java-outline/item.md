---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-27
closed_by: conductor
---

# tooling: java-outline without DIR reads the out-of-scope 4.2.3.5 folder

make java-outline with no DIR listed assets/decompiled/out-of-scope-Thaumcraft-4.2.3.5 classes. An agent that forgets DIR gets the wrong version.

## Comments

### 2026-12-27T22:35:16Z · @conductor

Worked round: the 4.2.3.5 source is now in target/out-of-scope/, outside assets/decompiled.
