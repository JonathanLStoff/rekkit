---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: icbm-3-code
closed: 2026-12-28
---

# blasts/mod.rs: Act::Next has no starting call

ExYuanZi calls ZhaPin.fuLan.doBaoZha(..., 50, -1) and bianZhong.doBaoZha(..., 55, -1) directly with callCount 50 and 55. nuclear emits Next for Stage Decay and Stage Mutation, which start at call 0. Add a start call to Act::Next, or a what-with-call, and pass 50 and 55.
