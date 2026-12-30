---
created: 2026-12-28
updated: 2026-12-29
type: task
status: done
priority: normal
epic: blood-magic-3
labels:
- key:alchemy-relay
- mod:blood_magic
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@blood-magic-reagents', '@blood-magic-acts', '@blood-magic-contracts-9', '@blood-magic-contracts-10']
closed: 2026-12-29
closed_by: conductor
---

# blood_magic: Alchemy relay, reagent conduit, router, segmenter and cleanser

Reagent conduit base (2 tanks of 2000, 20 units per tick, max 5 connections, colour averaged over the tanks). The alchemy relay is BlockReagentConduit -> TEReagentConduit; it stops when redstone-powered. The alchemic router (ItemAttunedCrystal) makes links between relays, the segmenter (ItemTankSegmenter) splits tanks, the cleanser (ItemDestinationClearer) clears a link's destination. The link rules are not in the spec: read them from TEReagentConduit and the three items. Done: L3 scenarios (20 units per tick, stop when powered, link by router, segment, clear) pass. Done: make contract-check MOD=blood_magic clean for the covered ids; their L3 scenarios pass. Hooks check the blood_magic: namespace first.

Size: ~130k tokens.
Covers: alchemy_relay, reagent_conduit, alchemic_router, alchemic_segmenter, alchemic_cleanser
Read first: spec Gap fills (spec-writer, alchemy-gaps pass), Reagents (api/alchemy/energy)
Java: TEReagentConduit, BlockReagentConduit, ItemAttunedCrystal, ItemTankSegmenter, ItemDestinationClearer
Files: mods/blood_magic/src/alchemy/conduit.rs, mods/blood_magic/hooks/src/glue/reagent.rs, mods/blood_magic/content/assets/blood_magic/models/block/alchemy_relay.json

## Comments

### 2026-12-30T02:46:40Z · @domain-builder-pro

[domain-builder-pro] partial: INTERIM. Relay tick, routes, router, segmenter and cleanser were already in hooks/src/glue/reagent.rs and were read, not yet compared with the Java (two fact-reading leaves still running). Only change so far: the relay redstone scenario was vacuous (its router had no reagent, so no link was made); it now links under redstone, then removes it and expects flow. Not played. No checks run yet.
Files: planning/mods/blood_magic.contract/alchemy_relay.json
Left: compare rules with the Java facts, tooltips, reagent-coloured icon label, route beams, scenarios for the 5-link cap, reach and tuned fills, then hooks-cargo, domain checks, contract-check, check-mods.

### 2026-12-30T02:48:33Z · @domain-builder-pro

[domain-builder-pro] done: Relay, router, segmenter and cleanser compared with the Java: tank, route, 20-unit and link rules matched. Added or corrected: the original's chat texts; tooltips; the set reagent in the item's name; a reagent-tinted label layer on the router and segmenter icons; the beams along links (every 100 ticks, 0.3 blocks a tick, seen while holding the router, segmenter, cleanser or divination sigil; none while powered; relay, calcinator and belljar). The segmenter's air click no longer clears its reagent (the Java never reaches that). The relay redstone scenario was vacuous and is rewritten. Checks: hooks clippy and fmt, domain check, clippy and fmt clean; contract-check 0; check-mods OK. NOTHING WAS PLAYED in game and no cargo test was run: every scenario of these four contracts is unplayed on this code.
Files: mods/blood_magic/src/reagent.rs, mods/blood_magic/hooks/src/lib.rs, mods/blood_magic/hooks/src/glue/reagent.rs, mods/blood_magic/hooks/src/glue/relay_render.rs, mods/blood_magic/content/assets/blood_magic/items/alchemic_router.json, mods/blood_magic/content/assets/blood_magic/items/alchemic_segmenter.json, mods/blood_magic/content/assets/blood_magic/models/item/alchemic_router.json, mods/blood_magic/content/assets/blood_magic/models/item/alchemic_segmenter.json, planning/mods/blood_magic.contract/alchemy_relay.json, planning/mods/blood_magic.contract/alchemic_router.json, planning/mods/blood_magic.contract/alchemic_segmenter.json, planning/mods/blood_magic.contract/alchemic_cleanser.json
NEW TEXTURES NEEDED before the next build is played: textures/item/alchemic_router_label.png and textures/item/alchemic_segmenter_label.png (the label only, near white, transparent elsewhere; the existing two PNGs become the body without the label). Until they exist the two icons show the missing texture and their photo scenarios fail. New scenarios: router sixth link and self link, router reach 6 not 7, router tinted icon, segmenter third click and sneak, relay tuned to one tank, relay two links share 20 units; changed: relay redstone, cleanser message. No scenario covers: tooltips, names with the reagent, beams, links across dimensions, sneak-click in air clearing the saved position. Beams are vanilla dust specks computed from game time, so one in flight vanishes when the item is put away or the relay is powered; the original's untinted white head sprite is not drawn and its small colour jitter is left out.

## Resolution

### 2026-12-30T02:48:33Z · @conductor

Relay, router, segmenter and cleanser compared with the Java: tank, route, 20-unit and link rules matched. Added or corrected: the original's chat texts; tooltips; the set reagent in the item's name;
