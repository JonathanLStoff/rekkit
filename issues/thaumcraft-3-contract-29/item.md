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

# thaumrust_3: contract-check cannot find the original sheets through asset-map.json

It says 'no thaumcraft/resources/ss_world.png in the archives of asset-map.json' for the logs and leaves (24 lines), and the same for other blocks such as arcane_bellows. assets/direwolf20/mods/Thaumcraft.zip exists and holds the sheet; asset-map.json names it only in 'source_jar'. Probably the key the checker reads is missing, not confirmed: the hooks do not let this role read the checker.

## Resolution

### 2026-12-28T06:33:30Z · @conductor

Fixed: asset-map.json has source_archives, contract-check finds the sheets.
