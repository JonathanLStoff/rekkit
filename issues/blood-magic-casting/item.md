---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: blood-magic-3
---

# blood_magic: casting must build World and start the chain at the paradigm's output neighbour

The spell casting ticket needs World (spell.rs) and the start position: the output neighbour of the paradigm when it accepts (World::accepting, private today). chain_at was not exposed because nothing calls it yet. Until then World is never constructed and clippy may report dead_code.
