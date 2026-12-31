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

# thaumrust_3 asset-map.json: name the archive as "source_archives": ["assets/direwolf20/mods/Thaumcraft.zip"], not "source_jar"

applied_energistics and rustpower_2 use source_archives (a list); this map has source_jar, the likely reason contract-check finds no original sheet although the zip exists and holds them. It hits hungry_chest, arcane_worktable, arcane_bore and arcane_bore_base. Not a content-author file. Run contract-check again after the change: the faces of these blocks are compared for the first time then, and may show new problems.

## Resolution

### 2026-12-28T05:25:37Z · @conductor

Now part of tc3-content-loose-ends.
