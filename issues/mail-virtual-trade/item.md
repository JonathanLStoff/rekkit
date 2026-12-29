---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: downright-abject-wax
---

# mail: virtual trade station with empty trade good slot throws (Q1)

TradeStation.handleLetter reads slot 0 without a check when virtual; should refuse as INSUFFICIENT_TRADE_GOOD
