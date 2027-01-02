---
created: 2026-12-28
updated: 2026-12-30
type: task
status: done
priority: normal
epic: blood-magic-3
labels:
- key:ritual_core-dismantler
- mod:blood_magic
- role:domain-builder
- step:3
- ticket
blocked_by: ['@blood-magic-ritual-3', '@blood-magic-six', '@blood-magic-contracts-3', '@blood-magic-contracts-4']
closed: 2026-12-30
closed_by: conductor
---

# blood_rust: Ritual dismantler: breaks a ritual stone at a master stone

Ritual dismantler (ItemRitualDismantler, EnergyItems): breakRitualStoneAtMasterStone (42-73) breaks a ritual stone at a master stone and returns it. may_change(owner, pos) before the break. Done: make contract-check clean for ritual_dismantler; its scenarios pass at their levels.

Size: ~110k tokens.
Covers: ritual_dismantler
Read first: spec Blood Magic: item registry (slice: items)
Java: ItemRitualDismantler#func_77648_a, ItemRitualDismantler#breakRitualStoneAtMasterStone
Files: mods/blood_magic/src/ritual/mod.rs, mods/blood_magic/hooks/src/glue/ritual_items.rs

## Comments

### 2026-12-30T03:48:34Z · @domain-builder

[domain-builder] partial: Ritual dismantler: the hook already existed; added the owner's may_change check before each stone is removed, stones handed back one by one (a large layout exceeds one stack), and the original's missing tooltip. Code complete; the 3 scenarios are unplayed.
Files: mods/blood_magic/hooks/src/glue/ritual_tools.rs, planning/mods/blood_magic.contract/ritual_dismantler.json
Checked: hooks-cargo check and clippy pass; domain crate cargo test (0 tests exist) and clippy pass; contract-check 0 problems; check-mods OK (existing warning: hooks do not register rekkit_hooks::logging). UNPLAYED: 'dismantler removes the water layout' (L3, now also expects slot 1 = 4 ritual stones), 'ritual_dismantler: max stack 1' (L2), 'ritual_dismantler: sprite' (L2). No scenario covers the tooltip, a protected area or a turned layout. Java read: energy per stone 0, stack 1, no durability. Differences from the original: (1) when several layouts match, the largest wins (same as activate(); the original's is HashMap order); (2) the matched facing is used for a ritual never activated (the original used the unturned one and missed stones); (3) stones go straight into the inventory, dropped at the feet when full, instead of item entities at the player. No shared-crate change needed.

### 2026-12-30T07:17:00Z · @domain-builder

[domain-builder] done: Ritual dismantler was already code-complete after the merge; verified against the contract and the original's behaviour, no edits needed. Its 5 scenarios are UNPLAYED (no build or game run in this slice).
Read and matched: Dismantler part in hooks/src/glue/ritual_tools.rs (registered through glue/mod.rs; tooltip wired in lib.rs; own item id guard; binds an unowned tool; master stone only; may_change per stone before the break; one ritual stone returned per stone removed; master stays; no LP cost, energy per stone is 0), item JSON (stack 1), model, lang, recipe (equals the parts/recipes.json entry). Passed: hooks clippy, domain clippy -D warnings, contract-check ('matches its contract', files only). UNPLAYED: L3 water layout, L3 activated turned layout, L2 stack, L2 sprite, L2 tooltip. Decisions kept, all differ from the original: (1) if several layouts match, the largest wins; (2) a turned ritual that was never activated also loses all its stones; (3) stones go into the inventory, dropped at the feet when full. The two follow_ups of the earlier partial report (diviner may_change guard, logging registration) are already fixed in this checkout. planning/classic-bug-policy.md here has no blood_rust text and no section 26 found by grep, so those decisions may not have been merged.

## Resolution

### 2026-12-30T07:17:00Z · @conductor

Ritual dismantler was already code-complete after the merge; verified against the contract and the original's behaviour, no edits needed. Its 5 scenarios are UNPLAYED (no build or game run in this sli
