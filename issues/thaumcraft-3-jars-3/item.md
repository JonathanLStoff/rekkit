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

# thaumrust_3: jars and the magic mirror should sound thaumrust_3:jar

BlockJar:14 uses JarStepSound("jar", 1.0, 1.0) and BlockMirror:17 JarStepSound("jar", 0.5, 2.0). No part in the hooks crate besides crystal_sound.rs answers sound_type, so they have the sounds of the vanilla block their JSON names. The event thaumrust_3:jar exists; copy glue/blocks/crystal_sound.rs.

## Resolution

### 2026-12-28T17:55:35Z · @conductor

In the ticket tc3-jar-sounds.
