---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: icbm-3-code
---

# rustbm: Act::Fragment needs an explosive: bool field (same as shrapnel report)

Fragment::new takes explosive, but the spray Act cannot carry it, so fragmentation fragments never explode.
