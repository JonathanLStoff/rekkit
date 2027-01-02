---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: openblocks-2-scaffold
closed: 2026-12-29
closed_by: conductor
---

# outline: target id duplicates vanilla minecraft:target

contract-check reports [duplicate -> spec-writer] for openblocks:target: 'Minecraft already has minecraft:target'. The outline entry needs a decision (rename, or a not_vanilla reason with the original's own id). Both target contract files use openblocks:target.

## Resolution

### 2026-12-30T00:56:08Z · @conductor

Kept: it is a different block (a folding board with its own scoring); both contracts now say so in not_vanilla.
