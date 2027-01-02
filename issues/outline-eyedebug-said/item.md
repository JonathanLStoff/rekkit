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

# outline: eyeDebug is said to print on a failed throw, the Java prints only on a found structure

planning/mods/openblocks.features.json, golden_eye eyeDebug attribute: 'a debug chat line on learn and on a failed throw'. In ItemGoldenEye#trySpawnEntity (Java lines 98-106) the debug line is printed only when the structure was found (structurePos != null); the failed throw (no tag, damage 100, or not found) prints nothing. The attribute should read 'on learn and on a successful throw search'.

## Resolution

### 2026-12-30T02:19:57Z · @conductor

Corrected: the line prints on learn and on a throw that found its structure (ItemGoldenEye.java 98-106).
