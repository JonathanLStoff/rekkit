---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: open
priority: normal
epic: thaumcraft-3-4
---

# thaumrust_3: the harness's patch cleanup must cope with warded blocks that restore themselves

WorldTicker puts warded glass and stone back after /setblock or /fill air, so a scenario that fails before its last step may leave glass that the next scenario on that patch meets. Not observed, since the block is not built yet.
