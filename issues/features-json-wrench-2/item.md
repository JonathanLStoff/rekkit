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

# features.json: wrench attribute 'right click on a block rotates it about the clicked face when it has that rotation' is inaccurate

OpenModsLib BlockRotationMode SIX_DIRECTIONS (line 240-241) and FOUR_DIRECTIONS (lines 178-184) set the facing to the clicked side; they do not turn about it (only FOUR's UP/DOWN turn about the vertical axis). Covers text can only be changed in the outline, so the outline text should say 'turns so its facing is the clicked side'. The contracts keep the outline text for now.

## Resolution

### 2026-12-30T01:25:32Z · @conductor

Corrected: turned by the clicked face; a six- or four-direction block then faces the clicked side.
