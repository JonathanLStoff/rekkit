---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: downright-abject-wax
---

# farm_logic-base and workbenches-circuit-boards must be ordered after farm_block-controller

The trait IFarmLogic, ICrop and IFarmListener, and the socket methods (onLoad, onInsertion, onRemoval hooks) are defined in farm_block-controller's controller.rs; the logic and circuit tickets need that order.
