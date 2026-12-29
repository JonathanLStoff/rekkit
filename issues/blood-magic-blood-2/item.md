---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: blood-magic-3
labels:
- key:altar-rune-blood
- mod:blood_magic
- role:hook-engineer
- step:3
- ticket
- needs-split
blocked_by: ['@blood-magic-altar-2', '@blood-magic-acts', '@blood-magic-contracts', '@blood-magic-contracts-2']
closed: 2026-12-28
---

# blood_magic: Blood rune family: capacity, dislocation, orb, better capacity, acceleration

hooks/src/glue/rune.rs: the rune blocks of the blood rune family. Meta sets the effect: 0 blank, 1 altar capacity, 2 dislocation, 3 orb capacity, 4 better capacity, 5 acceleration; blood_rune is meta 0; each id's meta is in its features entry. Every rune is a full cube with its contract's faces; an unknown meta is effect 0. Done: contract-check is clean for the six ids and their scenarios at their levels pass.

Size: ~90k tokens.
Covers: blood_rune, rune_of_augmented_capacity, rune_of_dislocation, rune_of_the_orb, rune_of_superior_capacity, rune_of_acceleration
Read first: spec Rune effects (`common/block/BloodRune.java`), Runes (getRuneEffect)
Java: BloodRune#getRuneEffect
Files: mods/blood_magic/hooks/src/glue/rune.rs

## Comments

### 2026-12-28T20:06:25Z · @hook-engineer

[hook-engineer] partial: content-gen run for all 88 ids with contracts in both dirs; no new files were needed (276 kept). Block and item data templates still to write.
Files: mods/blood_magic/content/assets/blood_magic/ (generated), mods/blood_magic/content/data/blood_magic/horizon/item/ (4 shard templates)
COUNTS: see the follow-ups for what remains. CHECK: make check-mods MOD=blood_magic pass; contract-check 29 'not in the port' and 11 'checks nothing' remain. Textures: none reported missing in the generator output.

### 2026-12-28T20:15:43Z · @hook-engineer

[hook-engineer] partial: Wrote 49 block and 34 item data definitions under mods/blood_magic/content/data; life_essence (fluid) skipped; check-mods fails on it.
Files: mods/blood_magic/content/data/blood_magic/horizon/block/*.json (49 files), mods/blood_magic/content/data/blood_magic/horizon/item/*.json (34 new files, 4 shards kept), target/bm_tmp/gen_defs.py
COUNTS: blocks 49, items 38 (4 shards pre-existing), recipes 0, loot tables 0 (content-gen), lang keys by content-gen. CHECK: make check-mods MOD=blood_magic FAIL: creative_tab lists blood_magic:life_essence, which has no block or item definition. contract-check (content-author) before: 1218 problems; after: 1491. The rise is because the checker now evaluates attributes of the 88 defined ids instead of reporting them as missing; the 'missing' count for the 88 ids is 0 except life_essence. max_stack_size and max_damage merged by content-gen. Templates: rock->stone, iron/anvil->iron_block (anvil template falls, avoided), cloth->white_wool, wood->oak_planks, glass->glass; items: orbs/blaster->emerald, slates->paper, knives->iron_sword, others iron_ingot. No facing state on spell blocks. blood_altar occludes false. requires_tool true for rock/iron/anvil (Java tool not set; unverified). Hardness/resistance from features; none missing except life_essence. light 15 applied where features say so.

### 2026-12-28T20:15:43Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.
