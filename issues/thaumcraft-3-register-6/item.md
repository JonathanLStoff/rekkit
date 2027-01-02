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

# thaumrust_3: register block tint sources for the crystal clusters

The placed clusters are grey until the hooks crate calls register_block_tint_sources: five layers (tintindex 0-4) per block. Colours (each channel / 220, clamped): air 0xFFFF92, fire 0xFF4601, water 0x00A7FF. Fits thaumcraft-3-crystal-8, hooks/src/glue/blocks/crystal_cluster.rs.

## Resolution

### 2026-12-28T06:33:30Z · @conductor

Settled since, a decision already taken (no creative tab entry, as the original), or the same as another issue.
