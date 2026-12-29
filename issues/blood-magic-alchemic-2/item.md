---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:alchemy-calcinator
- mod:blood_magic
- role:domain-builder
- step:3
- ticket
blocked_by: ['@blood-magic-alchemic', '@blood-magic-alchemy-3', '@blood-magic-reagents', '@blood-magic-soul-2', '@blood-magic-acts', '@blood-magic-contracts-9', '@blood-magic-contracts-10']
---

# blood_magic: Alchemic calcinator

TEAlchemicCalcinator extends the reagent conduit. LP 10 per tick from the orb in slot 0 (core-network); input slot 1; 200 ticks per reagent unit; fills a 2000-unit buffer tank. The buffer transfer rate is 20 (check the value in tickProgress). Done: L3 scenarios (one unit per 200 ticks, 10 LP per tick drained) and L4 (no LP stalls the calcinator) pass. Done: make contract-check MOD=blood_magic clean for the covered ids; their L3 scenarios pass. Hooks check the blood_magic: namespace first.

Size: ~110k tokens.
Covers: alchemic_calcinator
Read first: spec Reagents (api/alchemy/energy)
Java: TEAlchemicCalcinator#tickProgress, BlockAlchemicCalcinator
Files: mods/blood_magic/src/alchemy/calcinator.rs, mods/blood_magic/hooks/src/glue/alchemy.rs, mods/blood_magic/content/assets/blood_magic/models/block/alchemic_calcinator.json
