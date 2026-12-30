---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: icbm-3-code
---

# rustbm: lit-explosive glue takes over blast::light and chain reactions

glue/blast.rs light() is empty, and Act::Remove sets a TNT or explosive block to air without lighting it, where the original primes it (onBlockDestroyedByExplosion).
