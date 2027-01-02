---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: thermal-foundation-3
labels:
- key:fluids-behaviour
- mod:thermal_foundation
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@thermal-foundation-fluid-3', '@thermal-foundation-fluid-2', '@thermal-foundation-contract-53', '@thermal-foundation-contract-54']
---

# thermal_foundation: Active fluid blocks: ticks, rising gas, entity effects

Fluid tick, rising steam or aerotheum gas, and entity and block effects for pyrotheum, cryotheum, aerotheum, petrotheum, mana and steam, using the tables from fluids-tables. Engine gaps go to follow_up tickets, not local workarounds. Done: make contract-check clean for these six ids; their level 1, 3 and 5 scenarios pass, with a burn or freeze effect seen in game.

Size: ~160k tokens.
Covers: pyrotheum, cryotheum, aerotheum, petrotheum, mana, steam
Read first: spec Pyrotheum (`BlockFluidPyrotheum`, interactive), Cryotheum (`BlockFluidCryotheum`, interactive), Aerotheum (`BlockFluidAerotheum`), Petrotheum (`BlockFluidPetrotheum`, interactive), Mana (`BlockFluidMana`, interactive), Steam (`BlockFluidSteam`), Engine gaps
Files: mods/thermal_foundation/hooks/src/fluids.rs, planning/mods/thermal_foundation.contract/pyrotheum.json
