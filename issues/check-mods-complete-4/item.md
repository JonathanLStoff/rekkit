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

# check-mods COMPLETE=1 reports items listed in the creative tab only as {id, components} as missing

thaumrust_3 lists essentia_phial and wisp_essence once per aspect (48 entries each), yet both are reported 'not in any creative tab of the mod' (scripts/pack_mod.py:662). Probably only plain entries are counted; confirm in the script. This is the only thing failing the check for thaumrust_3.

## Resolution

### 2026-12-28T19:27:12Z · @conductor

scripts/pack_mod.py counts {id, components} entries.
