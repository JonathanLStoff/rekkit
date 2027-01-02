---
created: 2026-12-27
updated: 2026-12-27
type: feature
status: done
priority: normal
epic: thaumcraft-3-2-2
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: fix the reply format of `aspect get` in the spec's Test commands

Contracts match the reply but the spec does not say what it is. The shard scenarios need '<aspect> ... <amount>' with no other number between them, and 0 when the aspect is absent.

## Resolution

### 2026-12-28T03:15:24Z · @conductor

Corrected in the spec: planning/mods/thaumrust_3.md, 'Corrected from the Java', rounds 1 to 4 (2026-12-27).
