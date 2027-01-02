---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: the Thaumonomicon item must open the research map

Nothing calls glue::blocks::thaumonomicon_map::open() yet. The book item's ticket (thaumcraft-3-research-9) must call it on the client in use_item (ItemThaumonomicon#a:30-47) and play the page sound. Until then the map cannot be opened in the game.

## Resolution

### 2026-12-28T14:51:53Z · @conductor

In the ticket be1-gui-research-map.
