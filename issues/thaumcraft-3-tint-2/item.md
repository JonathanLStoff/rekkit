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

# thaumrust_3: tint research notes from the moment they are written, not from the first progress

Owner: domain-builder-pro, with hook-engineer for the glue test. Severity: medium. Port: mods/thaumrust_3/src/items/research_items.rs:46-50 leaves the overlay white while total_progress <= 0. Java: ItemResearchNotes#a(ur,int):55-62 tints whenever the damage is not 0, and the damage is the main aspect's id from the start (ResearchManager:54-55 and 69-70). The contract research_notes.json (overlay_tint) names only aspect id 0 as white. Fix: drop the progress condition. The unit test in mods/thaumrust_3/hooks/src/glue/items/research_items.rs:447-461 expects no colour at progress [0,0,0] and must change too. Same function, small: notes made from blank ones (lost research) keep damage 0 in the Java (createNote:264-281 does not set it), so they stay white, and their Discovery (damage 64) has the colour of aspect id 0, Wind (12632279); the port gives both the main aspect's colour. Follow the Java, or write the choice into the spec.

## Resolution

### 2026-12-28T21:23:59Z · @conductor

In tc3-notes-tint / tc3-jar-weather.
