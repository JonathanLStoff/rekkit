---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3
labels:
- step:1
- mod:thaumrust_3
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: spec linking pass

## Description

Clear the ticket check's remaining problems and correct the spec: contract pairs for features and shared ids, module tickets, deferred carpet and rod, spec corrections, recipe line ranges.

## Comments

### 2026-12-27T23:05:19Z · @spec-writer

[spec-writer] done: Ticket check is clean: 408 tickets, 47055k effort. Contract pairs, module tickets, deferrals and spec corrections are in.
Files: planning/mods/thaumrust_3.md, planning/mods/thaumrust_3.features.json, planning/mods/thaumrust_3.parts/items.md, planning/mods/thaumrust_3.parts/items.features.json, planning/mods/thaumrust_3.parts/entities.md, planning/mods/thaumrust_3.parts/entities.features.json, planning/mods/thaumrust_3.parts/blocks.md, planning/mods/thaumrust_3.parts/block_entities.md, planning/mods/thaumrust_3.parts/block_entities.features.json, planning/mods/thaumrust_3.parts/ore_gen.md, planning/mods/thaumrust_3.parts/ore_gen.features.json, planning/mods/thaumrust_3.parts/structure_gen.md, planning/mods/thaumrust_3.parts/other2.md, planning/mods/thaumrust_3.parts/other2.features.json, planning/mods/thaumrust_3.tickets/link.json, planning/mods/thaumrust_3.tickets/block_entities.json, planning/mods/thaumrust_3.tickets/block_entities2.json, planning/mods/thaumrust_3.tickets/blocks.json, planning/mods/thaumrust_3.tickets/entities.json, planning/mods/thaumrust_3.tickets/items.json, planning/mods/thaumrust_3.tickets/ore_gen.json, planning/mods/thaumrust_3.tickets/other.json, planning/mods/thaumrust_3.tickets/other2.json, planning/mods/thaumrust_3.tickets/structure_gen.json
STATUS: done. SPEC: planning/mods/thaumrust_3.md. TICKETS: 408, 47055k; 9 new in link.json (3 contract pairs, lk-modules-roots, lk-modules-src, lk-modules-glue). make fleet-tickets CHECK=1 exits 0: '408 tickets for thaumrust_3: sizes, roles, order, shared files and coverage are fine.' contract-check OWNER=spec-writer matches. No after names a missing key. All 82 Java members named in items.json resolve. DEFERRED FORM: no documented flag exists and a 'deferred' field on an entry was not accepted, so the 3 entries (flying_carpet item and entity, rod_of_the_nine_hells) moved from items/entities to a top-level 'deferred' list in the outline, with reason and date. Items 92 to 90, entities 18 to 17 in the outline. GLUE: be1/be2/bl code tickets named no glue file, so each got hooks/src/glue/blocks/<name>.rs for its src file. New attributes: node_magnet (3), mobs (2), flux (1, low-base queue). Order added: og-modules-sites after o3-modules. OPEN: 4 numbered open questions in the spec.

## Resolution

### 2026-12-27T23:05:19Z · @conductor

Ticket check is clean: 408 tickets, 47055k effort. Contract pairs, module tickets, deferrals and spec corrections are in.
