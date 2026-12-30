---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:sigils-movement
- mod:blood_magic
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@blood-magic-water-2', '@blood-magic-shared', '@blood-magic-contracts-11', '@blood-magic-contracts-12']
---

# blood_magic: Air, fast miner, haste, whirlwind and phantom bridge sigils

Air sigil LP 50, fast miner LP 100, haste LP 250, whirlwind LP 250, phantom bridge LP 100. Haste applies its effect as Act::Effect. The fast miner's area break and the bridge's placed blocks are scans budgeted per tick (continue next tick, never one long loop), and every block change calls may_change(owner, pos) first. Done: make contract-check clean for the five; their level 1, 3 and 4 scenarios pass.

Size: ~150k tokens.
Covers: air_sigil, sigil_of_the_fast_miner, sigil_of_haste, sigil_of_the_whirlwind, sigil_of_the_phantom_bridge
Read first: spec Gap fill: config defaults (BloodMagicConfiguration#syncConfig, lines 50-298), blood_magic: item registry (slice: items)
Java: SigilAir, SigilOfTheFastMiner, SigilOfHaste, SigilOfWind, SigilOfTheBridge
Files: mods/blood_magic/src/sigil/movement.rs, mods/blood_magic/hooks/src/glue/sigil.rs
