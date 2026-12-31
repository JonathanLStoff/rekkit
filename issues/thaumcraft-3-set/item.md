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

# thaumrust_3: set custom_model_data colors[0] on research notes and discoveries

The client items tint the overlay from minecraft:custom_model_data colors[0], as a select on custom_data needs an exact match and the 'tcr' list changes with progress. The Rust that writes 'tcr' must also set colors[0] to the main aspect's colour, and leave it unset (white) at progress 0 or for aspect id 0. Until then every overlay is white. Scenarios that give notes by command need the component too if they check the colour.

## Resolution

### 2026-12-28T06:33:29Z · @conductor

Now part of the ticket it-research-items.
