---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:alchemy-relay
- mod:blood_magic
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@blood-magic-reagents', '@blood-magic-acts', '@blood-magic-contracts-9', '@blood-magic-contracts-10']
---

# blood_magic: Alchemy relay, reagent conduit, router, segmenter and cleanser

Reagent conduit base (2 tanks of 2000, 20 units per tick, max 5 connections, colour averaged over the tanks). The alchemy relay is BlockReagentConduit -> TEReagentConduit; it stops when redstone-powered. The alchemic router (ItemAttunedCrystal) makes links between relays, the segmenter (ItemTankSegmenter) splits tanks, the cleanser (ItemDestinationClearer) clears a link's destination. The link rules are not in the spec: read them from TEReagentConduit and the three items. Done: L3 scenarios (20 units per tick, stop when powered, link by router, segment, clear) pass. Done: make contract-check MOD=blood_magic clean for the covered ids; their L3 scenarios pass. Hooks check the blood_magic: namespace first.

Size: ~130k tokens.
Covers: alchemy_relay, reagent_conduit, alchemic_router, alchemic_segmenter, alchemic_cleanser
Read first: spec Gap fills (spec-writer, alchemy-gaps pass), Reagents (api/alchemy/energy)
Java: TEReagentConduit, BlockReagentConduit, ItemAttunedCrystal, ItemTankSegmenter, ItemDestinationClearer
Files: mods/blood_magic/src/alchemy/conduit.rs, mods/blood_magic/hooks/src/glue/reagent.rs, mods/blood_magic/content/assets/blood_magic/models/block/alchemy_relay.json
