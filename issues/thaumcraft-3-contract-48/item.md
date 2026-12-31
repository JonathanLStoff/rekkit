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

# thaumrust_3: contract-check cannot compare faces, the Thaumcraft archive is not found

'no thaumcraft/resources/... in the archives of asset-map.json' for every face of these blocks and 228 other lines on this machine. Provide the archive, then run contract-check again for crystal_core and crystal_capacitor.

## Resolution

### 2026-12-28T06:33:30Z · @conductor

Fixed: asset-map.json has source_archives, contract-check finds the sheets.
