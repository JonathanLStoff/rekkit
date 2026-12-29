---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:rituals_b-routing-output-foci
- mod:blood_magic
- role:domain-builder
- step:3
- ticket
blocked_by: ['@blood-magic-input', '@blood-magic-contracts-3', '@blood-magic-contracts-4', '@blood-magic-ritual', '@blood-magic-acts']
---

# blood_magic: Output Routing Focus and its variants

Five output focus items (default, moditem, ignore meta, matchnbt, global); consecutive focus stacks form the paradigm (cleared when a non-focus stack follows). Hook in hooks/src/glue/routing.rs. Done: make contract-check clean for these ids and the routing feature.

Size: ~150k tokens.
Covers: default_output_routing_focus, output_routing_focus_moditem, output_routing_focus_ignore_meta, output_routing_focus_matchnbt, output_routing_focus_global, routing
Read first: spec Framework, Routing (common/routing), Gap fill: routing ritual tick (RitualEffectItemRouting#performEffect, lines 30-168)
Java: OutputRoutingFocus
Files: mods/blood_magic/src/ritual/routing.rs, mods/blood_magic/hooks/src/glue/routing.rs
