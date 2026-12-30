---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: soul-shards-2-2
---

# tooling: contract-check does not report on feature contract files

make contract-check MOD=soul_shards printed the same 36 problems before and after the four feature files were written, and never listed their uncovered attributes, so a missing feature scenario may go unnoticed there.
