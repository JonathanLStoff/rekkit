---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:alchemy-belljar
- mod:blood_magic
- role:domain-builder
- step:3
- ticket
blocked_by: ['@blood-magic-alchemy-3', '@blood-magic-contracts-9', '@blood-magic-contracts-10']
---

# blood_magic: Crystal belljar

BlockBelljar -> TEBellJar, which extends TEReagentConduit: 1 tank of 16000, 1 connection. Redstone output is 15 x amount / capacity. Done: L3 scenarios (redstone level by fill, single connection) pass. Done: make contract-check MOD=blood_magic clean for the covered ids; their L3 scenarios pass. Hooks check the blood_magic: namespace first.

Size: ~100k tokens.
Covers: crystal_belljar
Read first: spec Gap fills (spec-writer, alchemy-gaps pass), Reagents (api/alchemy/energy)
Java: TEBellJar, BlockBelljar
Files: mods/blood_magic/src/alchemy/belljar.rs, mods/blood_magic/hooks/src/glue/reagent.rs, mods/blood_magic/content/assets/blood_magic/models/block/crystal_belljar.json
