---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: icbm-3-code
---

# rustbm: Act::Next carries no grenade source

A grenade's blast is half as large for some kinds (Source.grenade). grenade.rs emits Act::Next { what, at } with no Source, so the glue cannot start the blast with grenade: true. Add the source to Act::Next (blasts/mod.rs, owned by the blasts worker).
