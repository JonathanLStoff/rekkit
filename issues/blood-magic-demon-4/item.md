---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:demons-village-hoard
- mod:blood_magic
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@blood-magic-guardian', '@blood-magic-demon-3', '@blood-magic-contracts-15', '@blood-magic-contracts-16']
---

# blood_magic: Demon hoards and hoard packets

Hoard chance 0.8, hoard delay 40, hoard limit 100 (the hoard runs only while the list holds at most 100). DemonPacketRegistry.spawnDemons takes the packet name, DemonType, tier and the guardian flag; a grunt packet spawns grunts through Act::Spawn. Only the packet logic is here; the portal calls it. Done: make contract-check clean for demon_hoard; its level 3 and 4 scenarios pass.

Size: ~150k tokens.
Covers: demon_hoard
Read first: spec Demon village and portal (common/demonVillage), Demon base (EntityDemon)
Java: DemonPacketRegistry, DemonHoardPacket, DemonPacketMinorGrunt, IHoardDemon, DemonType
Files: mods/blood_magic/src/demon/hoard.rs
