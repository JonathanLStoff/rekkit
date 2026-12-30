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

# thaumrust_3 test commands: `node flux` must answer the aspect's new amount, 0 as a read

Both contracts of the aura group read flux this way; the spec's Test commands section only says that it adds flux. Base and type of a node have no reader either.

## Resolution

### 2026-12-28T03:15:24Z · @conductor

In the spec's Test commands section; built by lk-test-commands and o3-regen.
