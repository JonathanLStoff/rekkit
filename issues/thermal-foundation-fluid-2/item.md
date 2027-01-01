---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: thermal-foundation-3
labels:
- key:fluids-content
- mod:thermal_foundation
- role:content-author
- step:3
- ticket
blocked_by: ['@thermal-foundation-contract-47', '@thermal-foundation-contract-48', '@thermal-foundation-contract-49', '@thermal-foundation-contract-50', '@thermal-foundation-contract-51', '@thermal-foundation-contract-52']
---

# thermal_foundation: Fluid content: 4 plain fluids

Fluid block contracts for redstone, glowstone, ender and coal fluids, with their block settings. Done: make contract-check clean for these 4 ids; their level 1, 3 and 5 scenarios pass.

Size: ~120k tokens.
Covers: redstone, glowstone, ender, coal
Read first: spec Fluid properties (`TFFluids.preInit`), Block settings (constructors), Redstone (`BlockFluidRedstone`), Glowstone (`BlockFluidGlowstone`), Ender (`BlockFluidEnder`), Coal (`BlockFluidCoal`)
Java: TFFluids.preInit
Files: planning/mods/thermal_foundation.contract/redstone.json, mods/thermal_foundation/content/assets/thermal_foundation/blocks/redstone.json
