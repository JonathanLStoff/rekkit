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

# magic_mirror: attach the jar step sound in native code

BlockMirror:17 uses JarStepSound; the mirror still sounds like vanilla glass. In hooks/src/glue/blocks/magic_mirror.rs register(), add r.block_part(block, super::step_sound::JAR) as brain_jar.rs:42 does. Issue magic-mirror-jar is closed as fixed but is not.

## Resolution

### 2026-12-28T20:24:18Z · @conductor

Now in ticket tc3-loose-3.
