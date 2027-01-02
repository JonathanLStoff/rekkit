---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: jars break and step with thaumrust_3:jar through a native sound_type_v2 part

The block JSON sounds field takes only a block id. hooks/src/glue/blocks/{warded_jar,brain_jar}.rs would answer sound_type_v2 with JAR_SOUND for both jars (JarStepSound:8-14).

## Resolution

### 2026-12-28T17:55:35Z · @conductor

In the ticket tc3-jar-sounds.
