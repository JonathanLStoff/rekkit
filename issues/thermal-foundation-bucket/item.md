---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: thermal-foundation-3
labels:
- key:fluids-buckets
- mod:thermal_foundation
- role:content-author
- step:3
- ticket
blocked_by: ['@thermal-foundation-contract-47', '@thermal-foundation-contract-48', '@thermal-foundation-contract-49', '@thermal-foundation-contract-50', '@thermal-foundation-contract-51', '@thermal-foundation-contract-52']
---

# thermal_foundation: Bucket content: 9 fluid buckets

Fluid bucket contracts for the nine fluid buckets (coal has no rarity), with stack size and tab. Done: make contract-check clean for these 9 ids; their level 1, 3 and 5 scenarios pass.

Size: ~100k tokens.
Covers: redstone_bucket, glowstone_bucket, ender_bucket, pyrotheum_bucket, cryotheum_bucket, aerotheum_bucket, petrotheum_bucket, mana_bucket, coal_bucket
Read first: spec Buckets (`TFItems.preInit`)
Java: TFItems.preInit
Files: planning/mods/thermal_foundation.contract/redstone_bucket.json, mods/thermal_foundation/content/assets/thermal_foundation/items/redstone_bucket.json
