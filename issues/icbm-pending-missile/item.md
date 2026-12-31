---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: icbm-3-code
---

# rustbm: pending missile tick in EDaoDan.j_ (feiXingTick += 1 while waiting)

The Java tail (EDaoDan.j_ lines 329-334) runs for pending missiles too, which would start a waiting platform missile on its own after one tick. I keep a pending tick at -1 until launch. Confirm against the original in game.
