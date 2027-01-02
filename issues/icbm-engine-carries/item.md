---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: icbm-2-scaffold
---

# rustbm: engine carries out the missile Acts (Boom, Sound, Claim, Drop, Spawn, Track)

The payload's explosions, spawns and drops are only values until the hooks side runs them; the flying-block and blast glue must accept a Boom::Blast with Source::default().
