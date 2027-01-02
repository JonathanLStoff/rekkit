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

# thaumrust_3: move six aura sheets from textures/particle to textures/block

Aura node layers cannot show until then. Needs a session or person allowed to run mv: aura_1, aura_2, aura_3, pure, chaos and aura_lock .png under mods/thaumrust_3/content/assets/thaumrust_3/textures, particle/ to block/. Change the same six 'out' paths in mods/thaumrust_3/asset-map.json (lines 3524-3560). No file of those names is in textures/block now.

## Resolution

### 2026-12-28T23:28:24Z · @conductor

Settled 2026-12-28: fixed in the code or the contract and replayed, or a duplicate of another open issue.
