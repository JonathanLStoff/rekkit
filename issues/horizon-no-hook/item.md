---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: thaumcraft-3
---

# horizon: no hook or read for an entity pushed by another (vanilla's needs-sync flag)

In 1.4.7 Entity#addVelocity, as I remember it, also sets isAirBorne, so mobs that push each other would give the research table's Flight bonus too. I found no push hook under horizon-mod-vocab/src/hooks and no needs_sync read, so the port counts jumps and knockback only.
