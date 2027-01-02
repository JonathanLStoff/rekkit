---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: contract faces name Bore.png and bellows.png, which asset-map.json's archives do not have

contract-check: 'no thaumcraft/resources/Bore.png in the archives of asset-map.json' for arcane_bore and arcane_bore_base, and the same for bellows.png on arcane_bellows. The contract files are the test-smith's.

## Resolution

### 2026-12-28T06:33:30Z · @conductor

Fixed: asset-map.json has source_archives, contract-check finds the sheets.
