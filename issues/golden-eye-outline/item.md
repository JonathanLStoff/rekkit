---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: openblocks-2-scaffold
closed: 2026-12-29
closed_by: conductor
---

# golden_eye outline: eyeDebug prints on a successful throw, not on a failed one

planning/mods/openblocks.features.json says 'a debug chat line on learn and on a failed throw'. The Java, ItemGoldenEye#trySpawnEntity (ItemGoldenEye.java:98-106), prints the 'found structure' debug line inside 'if (structurePos != null)', so the line is printed when the throw goes ahead; a failed throw prints nothing. The contract's covers keep the outline text; the scenario 'eyeDebug on' checks the learn line only.

## Resolution

### 2026-12-30T02:19:57Z · @conductor

Same mistake, corrected with outline-eyedebug-said.
