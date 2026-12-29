---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:alchemy-reagents
- mod:blood_magic
- role:domain-builder
- step:3
- ticket
blocked_by: ['@blood-magic-acts', '@blood-magic-scaffold', '@blood-magic-contracts-9', '@blood-magic-contracts-10']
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
