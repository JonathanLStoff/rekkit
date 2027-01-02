---
created: 2026-12-30
updated: 2026-12-30
type: bug
status: open
priority: normal
epic: openblocks-3-code
---

# horizon: register_client_item_extensions is declared and never asked

ClientItemExtensions::armor_layer_model has no caller in horizon-client, by reading its source. The bag is drawn by an entity layer instead.
