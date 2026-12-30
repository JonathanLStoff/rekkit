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

# rustbm spec slice: blasts_basic

Part mode on the slice blasts_basic: files in target/fleet/parts/icbm_slices/blasts_basic.txt, brief in target/fleet/prompts/icbm-slice.md

## Comments

### 2026-12-28T08:00:59Z · @spec-writer

[spec-writer] done: rustbm blasts_basic slice written: tick path of the 10 basic blast kinds, fragment entity, Toxin/Virus/Frost Bite effects; 0 blocks, 0 items, 1 entity, 13 features, 11 tickets (545k).
Files: planning/mods/icbm.parts/blasts_basic.md, planning/mods/icbm.parts/blasts_basic.features.json, planning/mods/icbm.tickets/blasts_basic.json
Counts: blocks 0, items 0, entities 1 (fragment), features 13 (blast_condensed, blast_shrapnel, blast_incendiary, blast_chemical, blast_anvil, blast_repulsive, blast_attractive, blast_fragmentation, blast_contagious, blast_breaching, blast_poison, blast_contagion, blast_frostbite), multiblocks 0, tickets 11 totalling 545k (2 test-smith contract tickets for fragment, 9 builders). Make fleet-tickets MOD=rustbm CHECK=1 shows no problems in blasts_basic lines (103 problems remain in other slices). Keys of other slices depended on: none by key; the explosive entity EZhaPin ("blast") and the block/item callers of createBaoZha are not in this slice and are assumed owned by the carriers or other blast slices (unread here). Kinds with a positive proceduralInterval (EZhaPin path) are not in this slice. Unread: Poison base class (poisonEntity radius rules), mobs pd/qu and mutants qk/qr (mapping unsure), vanilla potion constants ll.k/ll.q/ll.s/ll.t, DamageSource lh.k/lh.m/lh.o, blocks amq.aV/amq.aW/amq.au, threshold amq.as, EZhaPin ctor and NBT, the recipes in init(), renderers. Open questions: (1) Virus spread gate in PChuanRanDu is inverted vs intent (spreads only when shiBaoHu is true); (2) ExBianZhong never spawns the mutant; (3) ESuiPian.explode uses the last stuck cell, -1,-1,-1 if it never stuck; (4) Frost Bite kills below 3 hearts; (5) NaN direction when an entity is at the exact centre (doDamageEntities, pushEntities); (6) ExHuo and ExDuQi skip the server check; (7) the mapping of pd, qu, qk, qr and the potion/damage constants above. Not run: make fleet-inbox (the slice brief says not to).

## Resolution

### 2026-12-28T08:00:59Z · @conductor

rustbm blasts_basic slice written: tick path of the 10 basic blast kinds, fragment entity, Toxin/Virus/Frost Bite effects; 0 blocks, 0 items, 1 entity, 13 features, 11 tickets (545k).
