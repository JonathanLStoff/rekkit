---
created: 2026-12-27
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: asset-map.json names no archive, so contract-check cannot find Bore.png

contract-check reports 'no thaumcraft/resources/Bore.png in the archives of asset-map.json' for all 6 faces of arcane_bore and arcane_bore_base. The top of mods/thaumrust_3/asset-map.json has mod, resolution, notes, vanilla_ok, slices and copies, and a grep finds no archive key. The file is the texture owner's. Once it resolves, rerun the check: the contract names the whole 256x128 sheet as each face, which may not compare with box-UV faces.

## Resolution

### 2026-12-28T05:25:37Z · @conductor

Now part of tc3-content-loose-ends.
