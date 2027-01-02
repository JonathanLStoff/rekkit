---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: icbm-3-code
labels:
- key:blasts_waves-glue-a
- mod:icbm
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@icbm-flying-block', '@icbm-contracts-missiles', '@icbm-contracts-missiles-2', '@icbm-sonic-hypersonic', '@icbm-thermobaric-ender', '@icbm-blast-core']
---

# rustbm: Hooks glue: sonic, hypersonic, thermobaric, ender, flying block

The 26.4.1 Hooks side of these blasts and the flying block: the tick hook calls the pure logic, the world edits, entity motion writes, particles and sounds; the namespace check rustbm: on every hook. Never native or mixins. Done: make contract-check MOD=rustbm OWNER=hook-engineer clean for the covered ids; their level 3 and 4 scenarios pass.

Size: ~120k tokens.
Covers: blast_sonic, blast_hypersonic, blast_thermobaric, blast_ender, flying_block
Read first: spec blasts_waves: sonic blast, blasts_waves: hypersonic blast, blasts_waves: thermobaric blast, blasts_waves: ender blast, blasts_waves: flying block entity
Java: ExShengBuo#doBaoZha, ExWan#doBaoZha, EFeiBlock#j_
Files: mods/icbm/hooks/src/glue/sonic.rs, mods/icbm/hooks/src/glue/hypersonic.rs, mods/icbm/hooks/src/glue/thermobaric.rs, mods/icbm/hooks/src/glue/ender.rs, mods/icbm/hooks/src/glue/flying_block.rs
