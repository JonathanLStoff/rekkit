---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: call casting_wand::spend from what a wand pays for

Nothing calls the spend functions yet, so no vis is ever spent. Users: structures (thaumcraft-3-casting-5), the crucible (glue/crucible_wand.rs), and arcane crafting (has_charge and spend_quietly with the ItemPlace of worktable slot 10). The scenarios on costs, discounts, the message and the creative rule cannot pass before.

## Resolution

### 2026-12-28T06:33:29Z · @conductor

Now part of the ticket it-wand-trade,it-wand-excavation,it-portable-hole,it-wand-build,it-wand-service.
