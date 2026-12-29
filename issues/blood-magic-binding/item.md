---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:alchemy-agents
- mod:blood_magic
- role:domain-builder
- step:3
- ticket
blocked_by: ['@blood-magic-potion', '@blood-magic-acts', '@blood-magic-scaffold', '@blood-magic-contracts-9', '@blood-magic-contracts-10']
---

# blood_magic: Binding and filling agents, catalysts, binding explosion

Binding agents: success rate 0.4^n (weak) and 0.65^n (standard), n = potion effects in the flask; failure = 1 - rate and consumes the flask, ingredient and agent, then explodes at (x, y+1, z) with power 2.0 and no block damage (binding_explosion, an Explode act). Filling agents reduce the flask's damage by the amount for n (read the weak, standard and enhanced classes; the spec gives no amounts). Catalysts: mundane, average and greater tiers (levels 1, 2, 3); power sets concentration, lengthening sets the duration factor. Done: success rate and explosion L3 scenarios pass. Done: make contract-check MOD=blood_magic clean for the covered ids; their L3 scenarios pass. Hooks check the blood_magic: namespace first.

Size: ~150k tokens.
Covers: standard_binding_agent, weak_binding_agent, weak_filling_agent, standard_filling_agent, enhanced_filling_agent, mundane_power_catalyst, average_power_catalyst, greater_power_catalyst, mundane_lengthening_catalyst, average_lengthening_catalyst, greater_lengthening_catalyst, binding_agents, filling_agents, binding_explosion
Read first: spec Alchemy potions (flask, agents, catalysts), Gap fills (spec-writer, alchemy-gaps pass)
Java: StandardBindingAgent, WeakFillingAgent, EnhancedFillingAgent, MundanePowerCatalyst, MundaneLengtheningCatalyst
Files: mods/blood_magic/src/alchemy/agent.rs, mods/blood_magic/hooks/src/glue/flask.rs
