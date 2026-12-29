---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:demons-village
- mod:blood_magic
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@blood-magic-demon-2', '@blood-magic-demon-3', '@blood-magic-demon-4', '@blood-magic-core', '@blood-magic-acts', '@blood-magic-scaffold', '@blood-magic-contracts-15', '@blood-magic-contracts-16']
---

# blood_magic: Demon portal: start, party, tick, and the village tick

Start: a party after a delay, 1 chance in 20 per tick, then an explosion of power 15 and initialize (random demon type, 3x3 grid, cooldowns 10, 25, 40, one road, then the tier-1 portal building). Tick: lockdown timer, points, build stages 0 to 2, then on cooldown road (0.3), house (0.6), portal (0.5) or hoard (0.8). The spec says portal tick rate 1.0 but the config default is 0.1; check the class and state which one the port uses in the contract. Every placed block goes through may_change; the tick is budgeted. Done: make contract-check clean for demon_portal; its level 1, 3 and 5 scenarios pass.

Size: ~200k tokens.
Covers: demon_portal
Read first: spec Demon village and portal (common/demonVillage), Gap fill: config defaults (BloodMagicConfiguration#syncConfig, lines 50-298)
Java: BlockDemonPortal, TEDemonPortal
Files: mods/blood_magic/src/demon/village.rs, mods/blood_magic/hooks/src/glue/village.rs
