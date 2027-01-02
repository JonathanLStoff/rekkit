---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: icbm-3-code
labels:
- key:blasts_big-blast-entity
- mod:icbm
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@icbm-contracts-carriers', '@icbm-contracts-carriers-2', '@icbm-blast-core', '@icbm-blast-entity-2']
---

# rustbm: Blast entity driver and light beam entity

Tick driver for the blast entity (carriers-blast owns the entity class in explosive.rs): per-tick block budget, no chunk loads, ray list and lifted-block list saved (quirk fixed), the stages in order, damage with the NaN fix. Done: contract-check clean for blast; its level 3 and 5 scenarios pass.

Size: ~180k tokens.
Covers: blast, light_beam
Read first: spec blasts_big: EZhaPin entity and its tick, blasts_big: EZhaPin rendering (RZhaPin.a), blasts_big: quirks found in the Java
Java: EZhaPin#j_, EZhaPin#a, EZhaPin#b, ZhaPin#doDamageEntities, ZhaPin#baoZhaQian
Files: mods/icbm/src/blasts/mod.rs, mods/icbm/src/blasts/blast.rs, mods/icbm/hooks/src/glue/blast.rs
