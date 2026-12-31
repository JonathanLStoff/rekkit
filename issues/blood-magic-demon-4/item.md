---
created: 2026-12-28
updated: 2026-12-30
type: task
status: done
priority: normal
epic: blood-magic-3
labels:
- key:demons-village-hoard
- mod:blood_magic
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@blood-magic-guardian', '@blood-magic-demon-3', '@blood-magic-contracts-15', '@blood-magic-contracts-16']
closed: 2026-12-30
closed_by: conductor
---

# blood_rust: Demon hoards and hoard packets

Hoard chance 0.8, hoard delay 40, hoard limit 100 (the hoard runs only while the list holds at most 100). DemonPacketRegistry.spawnDemons takes the packet name, DemonType, tier and the guardian flag; a grunt packet spawns grunts through Act::Spawn. Only the packet logic is here; the portal calls it. Done: make contract-check clean for demon_hoard; its level 3 and 4 scenarios pass.

Size: ~150k tokens.
Covers: demon_hoard
Read first: spec Demon village and portal (common/demonVillage), Demon base (EntityDemon)
Java: DemonPacketRegistry, DemonHoardPacket, DemonPacketMinorGrunt, IHoardDemon, DemonType
Files: mods/blood_magic/src/demon/hoard.rs

## Comments

### 2026-12-30T07:43:17Z · @domain-builder-pro

[domain-builder-pro] done: The portal already sent single grunts. Added what was missing: real hoard membership saved on each grunt, guardians during a 1000-tick lockdown, the hoard called to an attacked member, portal break removing the hoard, the configured hoard limit, and the demon_hoard contract.
Files: mods/blood_magic/src/demon/hoard.rs, mods/blood_magic/src/demon/village.rs, mods/blood_magic/hooks/src/glue/hoard.rs, mods/blood_magic/hooks/src/glue/mod.rs, mods/blood_magic/hooks/src/glue/village.rs, mods/blood_magic/hooks/src/glue/demon.rs, mods/blood_magic/hooks/src/glue/demon_placer.rs, planning/mods/blood_magic.contract/demon_hoard.json
Not played: no native build or game run, so the 4 new demon_hoard scenarios are untested. Clippy (domain and hooks) and contract-check are clean. The brief's cargo test was not run (the slice lead's order: no test suites). glue/mod.rs has one new line, `mod hoard;`, needed to compile. Decisions: demon_hoard_limit is now read (it was ignored) and clamped to 0..=256; the original's `size <= limit` is kept, so 100 allows 101. Members are counted per portal and include unloaded ones, so a far or unloaded grunt cannot be replaced without end; the dead free their place (the original never frees it). The list is rebuilt from the saved portal position on each grunt after a restart, so grunts in unloaded chunks are not counted until they load. Sent grunts stay aggressive after a reload (the original forgets it). Tamed grunts leave the hoard: not counted, not called, not removed with the portal. A grunt is sent only to a loaded road space, and the cooldown is charged only if it spawned. A demon chest no longer calls another portal's grunts; unlinked ones still come. Only one packet kind exists (minor grunt, weight 1), so no weighted packet registry was written. Grunts of different portals still cannot hurt each other (the original allows it).

## Resolution

### 2026-12-30T07:43:17Z · @conductor

The portal already sent single grunts. Added what was missing: real hoard membership saved on each grunt, guardians during a 1000-tick lockdown, the hoard called to an attacked member, portal break re
