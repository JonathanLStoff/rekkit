---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: achingly-humdrum-wall
labels:
- mod:icbm
- step:1
closed: 2026-12-28
closed_by: conductor
---

# rustbm spec slice: blasts_waves

Part mode on the slice blasts_waves: files in target/fleet/parts/icbm_slices/blasts_waves.txt, brief in target/fleet/prompts/icbm-slice.md

## Comments

### 2026-12-28T08:06:27Z · @spec-writer

[spec-writer] done: blasts_waves slice: sonic, hypersonic, thermobaric, ender, rejuvenation, anti-gravitational, EMP, decay blasts and the flying block entity written up with formulas, ticks and tickets.
Files: planning/mods/icbm.parts/blasts_waves.md, planning/mods/icbm.parts/blasts_waves.features.json, planning/mods/icbm.tickets/blasts_waves.json
Counts: 0 blocks, 0 items, 8 features (blast_sonic, blast_hypersonic, blast_thermobaric, blast_ender, blast_rejuvenation, blast_anti_gravitational, blast_emp, blast_decay), 1 entity (flying_block), 0 multiblocks, 9 tickets (about 1010k tokens; 2 contract tickets for flying_block, 5 domain-builder, 2 hook-engineer). make fleet-tickets MOD=rustbm CHECK=1 clean for blasts_waves lines. Depends on other slices: key carriers-registry (explosive.rs, used by every blast ticket); the explosive tick, ray scheduling and ZhaPin base methods (baoZhaQian default, baoZhaHou default, doDamageEntities) belong to blasts_basic (its ticket keys not known here); the EMP-blast explosive block (EZhaDan) and the decay block ZhuYao.bFuShe belong to carriers/main slices. Unread: ZhaPin base doBaoZha dispatch (how callCount and radius are passed, and the base proceduralInterval default used by ExHuanYuan and ExFuLan), EZhaPin tick, BZhaDan.yinZha, ZhuYaoZhaPin fields bJia and bFuShe ids, EDaoDan.explode, RadarRegistry, IEMPItem/IEMPBlock interfaces, Chunk fields (xPosition, zPosition, modified flag: not found in names.tsv), WorldProvider dimension id (not found in names.tsv), EFeiBlock flags m and the name method an (not found in names.tsv). Vanilla names all taken from names.tsv. Quirks kept (named in the md): thermobaric sound rustbm.redmatter, thermobaric ray loop inclusive boundary (801 rays a tick), anti-gravitational AABB top absolute y 100, EMP forcefield drain (int) rand is 0, EMP round(x+y) smoke test, NENG_LIANG constants unused. Open for the design: hypersonic 48-cube clear, EMP wave and decay sphere (about 523k cells each in one Java tick) need a per-tick budget; rejuvenation regenerates a chunk (the one place a blast loads a chunk, as the Java does).

## Resolution

### 2026-12-28T08:06:28Z · @conductor

blasts_waves slice: sonic, hypersonic, thermobaric, ender, rejuvenation, anti-gravitational, EMP, decay blasts and the flying block entity written up with formulas, ticks and tickets.
