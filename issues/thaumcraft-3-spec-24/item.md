---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-2-2
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3 spec: the Nether totem never stands in the original, and totem heights are 2 to 4 in the open

ThaumcraftWorldGenerator#generateAura:81 takes getFirstUncoveredY - 1 in the Nether, one block below the top one, so the block over it is solid and count stays 1 (:97-103): no totem unless y 5 is already air. Also :99-103 need one block of air, not two, and the stop roll at :111 starts after the second totem, so 1 only happens when the second block is taken. The spec's 'Aura node placement' says 1 in 2 in the Nether, 2 blocks of air, 1 to 4. A person should decide whether the port keeps the Nether quirk.

## Resolution

### 2026-12-28T03:15:24Z · @conductor

Corrected in the spec: planning/mods/thaumrust_3.md, 'Corrected from the Java', rounds 1 to 4 (2026-12-27).
