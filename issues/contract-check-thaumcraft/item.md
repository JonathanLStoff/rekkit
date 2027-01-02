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

# contract-check: thaumrust_3 sprite sheets reported missing from the archive

make contract-check MOD=thaumrust_3 says 'no thaumcraft/resources/ss_world.png in the archives of asset-map.json' (also ss_core, Bore, bellows, chesthungry, worktable) for 58 icons and 26 blocks' faces. ss_world.png, ss_core.png and Bore.png were confirmed in assets/direwolf20/mods/Thaumcraft.zip, which asset-map.json names as source_jar. Cause not investigated (toolchain is off limits to the role). Until fixed no sprite of the mod is really checked and no item ticket can be clean.

## Resolution

### 2026-12-28T06:33:30Z · @conductor

Fixed: asset-map.json has source_archives, contract-check finds the sheets.
