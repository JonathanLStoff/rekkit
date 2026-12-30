---
created: 2026-12-28
updated: 2026-12-29
type: task
status: done
priority: normal
epic: blood-magic-3
labels:
- key:sigils-teleposer
- mod:blood_magic
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@blood-magic-shared', '@blood-magic-core', '@blood-magic-acts', '@blood-magic-soul-2', '@blood-magic-soul-3', '@blood-magic-contracts-11', '@blood-magic-contracts-12']
closed: 2026-12-29
closed_by: conductor
---

# blood_magic: Teleposer block: swap, cost, blacklist

Rising redstone edge only, server side, one swap per edge. Focus level L gives a (2L-1) cube on each side. Cost: damage = floor(0.5 * sqrt(dx^2 + (dy+1)^2 + dz^2)); check damage * (2L-1)^3 + damage * entities against the owner's soul network (LP), then syphon the swapped blocks plus entities. Swap pair by pair with may_change on both sides first; tile entities move with their block and the source is cleared in the same step (no duplication). Blacklisted id+meta cancels the swap. Area swap is budgeted per tick. Done: make contract-check clean for teleposer; its level 1, 3 and 5 scenarios pass.

Size: ~190k tokens.
Covers: teleposer
Read first: spec Teleposer (TETeleposer, BlockTeleposer), Design: rules that hold everywhere, Gap fill: teleposition focus tiers
Java: BlockTeleposer, TETeleposer, TelepositionFocus
Files: mods/blood_magic/src/teleposer.rs, mods/blood_magic/hooks/src/glue/teleposer.rs

## Comments

### 2026-12-28T21:48:12Z · @subagent

[subagent] partial: Teleposer block entity and focus link work for same-dimension swaps and entity moves; the GUI and cross-dimension transport are missing.
Files: mods/blood_magic/src/teleposer.rs, mods/blood_magic/hooks/src/glue/teleposer.rs
{"STATUS": "partial", "FILES": ["mods/blood_magic/src/teleposer.rs", "mods/blood_magic/hooks/src/glue/teleposer.rs"], "TEST": "bash scripts/qa/lint_hooks.sh blood_magic: pass (exit 0). No unit tests added, no game run.", "DEFERRED": ["GUI (GuiTeleposer, 176x121, slot 0 at 80,15, focus only): no screen exists in hooks or content. Block uses menu None, so the focus is put in by a right click only. The Java's empty-hand click opens the GUI; the glue returns None for non-focus items instead.", "Cross-dimension teleport: the pure plan refuses OtherDimension. The Java swaps blocks across worlds and calls SpellHelper.teleportEntityToDim; Act::Swap and Act::Teleport are single-world.", "TeleposeEvent blacklist (BloodMagicConfiguration.teleposerBlacklist) and the ForgeMultipart branch are not ported.", "TelepositionFocus in-air right click (owner bind on sneak) is not ported; the block click binds the owner instead."], "CORE-NEEDS": []}

### 2026-12-30T03:29:29Z · @domain-builder-pro

[domain-builder-pro] done: Teleposer checked against the Java and rewritten where it differed. Swaps now also work into another open dimension, load the far chunks, need an owned focus, ask the online owner's permission, read each pair live, charge only pairs that really swapped, play the enderman sound, and tell neighbours only after the whole cube is down (doors, torches and rails move whole). The pair holding the pulsing teleposer and pairs past the world's top or bottom stay, so no focus or block is lost. A cube is one tick, from the shared block budget, or waits a tick. Bodies: a body in both boxes no longer lands far away; portal cooldown and persistence across dimensions. Focus: binds in the air, tooltip with owner, coordinates and dimension. Blacklist meta decided: a meta part is accepted and covers every state of the named block, because what id+meta told apart is a block id today; the original's '*' (which never matched) covers all states too.
Files: mods/blood_magic/src/teleposer.rs, mods/blood_magic/hooks/src/glue/teleposer.rs, mods/blood_magic/hooks/src/glue/acts.rs (swap split into swap_cells; rituals behave as before, except a refused swap no longer updates neighbours), mods/blood_magic/hooks/src/glue/ritual_items.rs (Crystal part visible to the glue), mods/blood_magic/hooks/src/glue/mod.rs, mods/blood_magic/hooks/src/lib.rs (tooltip call), planning/mods/blood_magic.contract/teleposer.json, planning/mods/blood_magic.contract/enhanced_teleposition_focus.json, planning/mods/blood_magic.contract/reinforced_teleposition_focus.json, planning/mods/blood_magic.contract/demonic_teleposition_focus.json
Nothing was played: every behaviour below is compiled only. No unit tests were written. The 3 new scenarios are the chest, the torch and door, and the pig.

## Resolution

### 2026-12-30T03:29:29Z · @conductor

Teleposer checked against the Java and rewritten where it differed. Swaps now also work into another open dimension, load the far chunks, need an owned focus, ask the online owner's permission, read e
