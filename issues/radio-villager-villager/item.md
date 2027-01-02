---
created: 2026-12-29
updated: 2026-12-29
type: feature
status: done
priority: normal
epic: open-blocks
closed: 2026-12-29
---

# Radio villager: villager profession id on Horizon

The original registers profession 6156 with Forge; the port has no profession id. Needs an engine answer (hook-find) before base-shared-a.

## Resolution

### 2026-12-29T22:43:57Z · @issuectl

Answered: register_villager_professions declares openblocks:radio; register_villager_types is not needed.
