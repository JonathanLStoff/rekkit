---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:altar-shards
- mod:blood_magic
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@blood-magic-slates', '@blood-magic-contracts', '@blood-magic-contracts-2']
---

# blood_magic: Shards and orb of testing

hooks/src/glue/altar.rs (after the slates ticket): weak_blood_shard is the input of the master orb recipe (tier 4, 40000 LP) and demon_blood_shard of the archmage orb (tier 5, 75000 LP). life_shard, soul_shard and orb_of_testing: read their classes. Done: contract-check is clean for the five ids and their scenarios at their levels pass.

Size: ~90k tokens.
Covers: weak_blood_shard, demon_blood_shard, life_shard, soul_shard, orb_of_testing
Read first: spec Orb capacities (`ModItems#init` for the constructor argument, `EnergyBattery` base maxEssence)
Files: mods/blood_magic/hooks/src/glue/altar.rs
