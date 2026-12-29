---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:rituals_a-world-crush-knife
- mod:blood_magic
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@blood-magic-ritual', '@blood-magic-core', '@blood-magic-acts', '@blood-magic-soul-2', '@blood-magic-contracts-3', '@blood-magic-contracts-4', '@blood-magic-aw003', '@blood-magic-self', '@blood-magic-contracts-17', '@blood-magic-contracts-18']
---

# blood_magic: AW010 and AW015: Crusher and Feathered Knife

Crusher mines one block per cycle (world time % 10 == 5) from the 3x3 column y-3..y-1 into the inventory on y+1. Feathered Knife needs a blood altar within x,z 5 and y 10 (altar lane ticket, open): the altar read is an area scan, budgeted. Build the Ritual impl(s) in the file named by the ticket (its module exists from scaffold with a register fn; the framework registry calls it). AW010 Ritual of the Crusher: activation 2500 LP, refresh 7 LP, crystal 1, period every 10 ticks, on world time % 10 == 5. AW015 Ritual of the Feathered Knife: activation 50000 LP, refresh 20 LP, crystal 1, period every 20 ticks (10 with potentia).  Acts only: return Act values (core-acts carries them out); no engine call. Area scans are budgeted per tick and resume next tick; may_change(owner, pos) before any block changes; LP through the network, never EU; the original quirks stay and are named in the contract. Done: make contract-check clean for AW010, AW015; their scenarios pass at their levels.

Size: ~180k tokens.
Covers: ritual_crusher, ritual_feathered_knife
Read first: spec Framework, AW010 Ritual of the Crusher (crushing), tier 1, AW015 Ritual of the Feathered Knife (feathered knife), tier 1
Java: RitualEffectCrushing#performEffect, RitualEffectFeatheredKnife#performEffect
Files: mods/blood_magic/src/ritual/world.rs
