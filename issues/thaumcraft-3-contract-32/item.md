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

# thaumrust_3: contract-check cannot find the original sheets in the asset-map archives

186 lines mod-wide say 'in the archives of asset-map.json', five of them for these golem placers (ss_core.png#213-215, 218, 219). Cause not looked into: either asset-map.json names no archive with the sheet, or the archive is missing on this machine. Re-run contract-check once fixed; until then no icon is compared.

## Resolution

### 2026-12-28T05:53:31Z · @conductor

pack_mod.py fixed; the rest is in the tickets it-content-placers-a, it-golem-placer and tc3-content-loose-ends.
