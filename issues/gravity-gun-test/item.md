---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: gravity-gun-2-2
closed: 2026-12-28
closed_by: conductor
---

# gravity_gun: test the server hooks of the held gun without the client's click filter

The outline asks for the stops on the server too (left_click_block, attack_entity, on_item_use_first, use_item, entity_interact); mouse clicks never reach them once client_click_input works.

## Resolution

### 2026-12-29T04:31:12Z · @conductor

The server's own stops are unit tested and the live held_gun scenarios pass; a client without the click filter cannot be had in the harness.
