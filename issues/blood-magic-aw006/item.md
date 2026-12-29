---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:rituals_a-player-binding
- mod:blood_magic
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@blood-magic-ritual', '@blood-magic-core', '@blood-magic-acts', '@blood-magic-soul-2', '@blood-magic-contracts-3', '@blood-magic-contracts-4', '@blood-magic-bound', '@blood-magic-contracts-17', '@blood-magic-contracts-18']
---

# blood_magic: AW006 and AW007: Binding and Unbinding

Binding accepts one item on y+1 that BindingRegistry takes, counts a cooldown, then binds. Unbinding takes an item on y+1 and unowns IBindable items; bound armour pieces need the armour lane (open). Build the Ritual impl(s) in the file named by the ticket (its module exists from scaffold with a register fn; the framework registry calls it). AW006 Ritual of Binding: activation 5000 LP, refresh 0 LP, crystal 1, period every tick. AW007 Ritual of Unbinding: activation 30000 LP, refresh 0 LP, crystal 1, period every tick; refresh syphoned on a drop.  Acts only: return Act values (core-acts carries them out); no engine call. Area scans are budgeted per tick and resume next tick; may_change(owner, pos) before any block changes; LP through the network, never EU; the original quirks stay and are named in the contract. Done: make contract-check clean for AW006, AW007; their scenarios pass at their levels.

Size: ~180k tokens.
Covers: ritual_binding, ritual_unbinding
Read first: spec Framework, AW006 Ritual of Binding (binding), tier 1: performEffect and layout read, rest not read, AW007 Ritual of Unbinding (unbinding), tier 1
Java: RitualEffectBinding#performEffect, RitualEffectUnbinding#performEffect
Files: mods/blood_magic/src/ritual/player.rs
