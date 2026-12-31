---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-5
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: parchment.png and notes_parchment.png are the same picture, and contract-check refuses it

The original has one parchment.png; textures-17 asked for it as gui/notes_parchment.png and this ticket as gui/parchment.png. contract-check says '2 screens are the same picture'. Nothing under mods/thaumrust_3 names either file yet, so choose one name, delete the other file and its asset-map.json entry, and give the name to whoever builds the research table screen and the notes in the hand. Redrawing one, as the check suggests, would replace original art.

## Resolution

### 2026-12-28T07:35:06Z · @conductor

Done since, or the same as another issue or ticket (tc3-content-loose-2, tc3-models-a, tc3-models-b, tc3-fixes-a).
