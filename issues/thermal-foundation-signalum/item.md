---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: thermal-foundation-3
labels:
- key:blocks-signalum-block
- mod:thermal_foundation
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@thermal-foundation-storage', '@thermal-foundation-contract-65', '@thermal-foundation-contract-66']
---

# thermal_foundation: Signalum block: redstone behaviour and registration

Signalum block registration and its redstone output as the outline describes; register it through the shared hooks entry point. Done: make contract-check clean for signalum_block; its level 1, 3 and 5 scenarios pass, including the redstone scenario read in game.

Size: ~110k tokens.
Covers: signalum_block
Read first: spec Registry: storage blocks
Files: mods/thermal_foundation/hooks/src/storage.rs, mods/thermal_foundation/hooks/src/lib.rs, planning/mods/thermal_foundation.contract/signalum_block.json
