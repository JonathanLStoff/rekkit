---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: icbm-3-code
---

# horizon: player inventory access for the EMP signal (IEMPItem, IItemElectric setJoules 0, ICustomElectricItem discharge)

No player-slot API in horizon-mod-vocab/src/host (only container_* at BlockSide, items.rs:420-438). Needs a host call to read and write a player's inventory slots and a discharge call. Add to planning/horizon-gaps.md.
