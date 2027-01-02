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

# Fix the NBT and component names for wand vis, golem core and golem accessories in the spec

Contracts read vis on the stack and GolemType on the golem by the original's names. The spec says core and accessories are components but gives no names, so a builder may pick others and break the scenarios.

## Resolution

### 2026-12-28T03:15:24Z · @conductor

Corrected in the spec: planning/mods/thaumrust_3.md, 'Corrected from the Java', rounds 1 to 4 (2026-12-27).
