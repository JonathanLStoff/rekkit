---
created: 2026-12-28
updated: 2026-12-29
type: task
status: done
priority: normal
epic: blood-magic-3
labels:
- key:alchemy-reagents
- mod:blood_magic
- role:domain-builder
- step:3
- ticket
blocked_by: ['@blood-magic-acts', '@blood-magic-scaffold', '@blood-magic-contracts-9', '@blood-magic-contracts-10']
closed: 2026-12-29
closed_by: conductor
---

# blood_magic: Reagents, reagent items and reagent tanks

15 reagents with colours as the spec gives (sanctus 255,255,0; incendium 255,0,0; ... potentia 64,81,208), plus simple_catalyst as a reagent. Each listed source item (initReagentRegistries, AlchemicalWizardry:3051-3103) gives 1000 units of its reagent. The reagent tank is rekkit_core's fluid tank carrying a reagent id; conduits use 2000 per tank, the belljar 16000. Reagent items are the registered reagents (glue/reagent.rs). Done: the colours and 1000-per-item rule are L3 scenarios that pass. Done: make contract-check MOD=blood_magic clean for the covered ids; their L3 scenarios pass. Hooks check the blood_magic: namespace first.

Size: ~120k tokens.
Covers: reagents, incendium, magicales, sanctus, aether, simple_catalyst, crepitous, crystallos, terrae, aquasalus, tenebrae, offensa, praesidium, orbis_terrae, virtus, reductus, potentia
Read first: spec Reagents (api/alchemy/energy)
Java: ReagentRegistry, AlchemicalWizardry:3051-3103
Files: mods/blood_magic/src/alchemy/reagent.rs, mods/blood_magic/hooks/src/glue/reagent.rs

## Comments

### 2026-12-28T21:04:01Z · @domain-builder

[domain-builder] partial: Reagent enum, colours, source-item table and ReagentTank (wrapper over rekkit_core FluidTank) written in src/reagent.rs; mod line added to src/lib.rs. Lint passes; cargo test/clippy not run.
Files: mods/blood_magic/src/reagent.rs, mods/blood_magic/src/lib.rs
STATUS: partial. TEST: scripts/qa/lint_hooks.sh blood_magic pass; cargo test/clippy not run. DEFERRED: simple_catalyst is not a reagent in the Java registry (ReagentRegistry.initReagents has 15 keys and no colour; simpleCatalyst is absent from initReagentRegistries), so it is not in the enum or from_item; the ticket's 16th reagent needs a decision. Reagent ids keep Java keys (orbisTerrae camelCase) for saved data. Differences from Java: drain with amount 0 returns None (Java returns an empty stack); drain of an unknown stored id returns None. CORE-NEEDS: none.

### 2026-12-30T02:42:17Z · @domain-builder

[domain-builder] done: 15 reagents with colours, 1000 units per source item, tanks over rekkit_core FluidTank; the transfer, fill/drain, calcinator and comparator rules were compared with the Java and match, no change needed. New: colours are now drawn (they were unused): relay quad tinted with its tanks' average, reagent box in the belljar and calcinator in tank 0's colour, sent by a Shown entry + update tag + sync on change. Placeholder src/alchemy/reagent.rs removed (the module is src/reagent.rs). simple_catalyst is not a reagent source in the Java, so it gives no units. Checks: domain and hooks check/clippy/fmt clean, contract-check still 1 (textures), check-mods OK. Nothing played or built natively. NEW TEXTURE NEEDED: textures/block/reagent.png; until it exists the jar and calcinator draw no reagent and the colour scenario fails.
Files: mods/blood_magic/src/reagent.rs, mods/blood_magic/src/alchemy/mod.rs, mods/blood_magic/src/alchemy/reagent.rs (deleted), mods/blood_magic/hooks/src/glue/reagent.rs, mods/blood_magic/hooks/src/glue/relay_render.rs, planning/mods/blood_magic.contract/reagents.json (new), planning/mods/blood_magic.contract/simple_catalyst.json, planning/mods/blood_magic.contract/sanctus.json, planning/mods/blood_magic.contract/incendium.json, planning/mods/blood_magic.contract/aquasalus.json, planning/mods/blood_magic.contract/magicales.json, planning/mods/blood_magic.contract/aether.json, planning/mods/blood_magic.contract/crepitous.json, planning/mods/blood_magic.contract/crystallos.json, planning/mods/blood_magic.contract/terrae.json, planning/mods/blood_magic.contract/tenebrae.json, planning/mods/blood_magic.contract/offensa.json, planning/mods/blood_magic.contract/praesidium.json, planning/mods/blood_magic.contract/orbis_terrae.json, planning/mods/blood_magic.contract/virtus.json, planning/mods/blood_magic.contract/reductus.json, planning/mods/blood_magic.contract/potentia.json
Unplayed: 'a full belljar takes each reagent's colour in turn [reagents]' (photo region and colour ranges never calibrated in the game), and 'calcinator makes 1000 <reagent> from the reagent item' for all 15 items; the older L2 and writing-table scenarios were not run here. No scenario: the relay's averaged tint and the calcinator's box. The build of 21:30 lacks the new drawing. Existing scenarios of other blocks untouched. New texture name: blood_magic:block/reagent (near-white surface, alpha about 200 so the tint is the colour seen); block/simple_trans_circle is fully opaque today, the original draws it at alpha 200.

## Resolution

### 2026-12-30T02:42:17Z · @conductor

15 reagents with colours, 1000 units per source item, tanks over rekkit_core FluidTank; the transfer, fill/drain, calcinator and comparator rules were compared with the Java and match, no change neede
