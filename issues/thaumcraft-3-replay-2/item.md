---
created: 2026-12-29
updated: 2026-12-30
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-30
closed_by: conductor
---

# thaumrust_3: replay three wispy essences into a boiling crucible several times in a game

The cause was found by reading the engine and the fix is tested on a model only. The fault showed in some runs only, so repeated runs should each give three essences' worth.

## Comments

### 2026-12-30T09:31:15Z · @conductor

Played on 241c96ae1f61-15e080101954 in six games at once: the three-essence scenario gave 12 Fire, 3 Spirit and 3 Flux six times of six, and the six other wispy essence scenarios passed each time.
