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

# openblocks paint_brush: outline has no shared/not_shared key, so the rustpower_2 duplicate check still fires

planning/mods/openblocks.features.json items[12] (paint_brush) has no not_shared entry; both contract files carry not_shared, and make contract-check and check_b still report [duplicate -> spec-writer]. Java: ItemPaintBrush is OpenBlocks' own item (decision in planning/mods/openblocks.groups.md is for the same id in rustpower_2). Spec-writer to put the key on the outline entry or record the shared decision.

## Resolution

### 2026-12-30T01:59:50Z · @conductor

Corrected in af0cc492: paint_brush and canvas say not_shared, with the reason, in the features file; contract-check no longer names a duplicate.
