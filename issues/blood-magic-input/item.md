---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:rituals_b-routing-input-focus
- mod:blood_magic
- role:domain-builder
- step:3
- ticket
- needs-split
blocked_by: ['@blood-magic-contracts-3', '@blood-magic-contracts-4', '@blood-magic-ritual', '@blood-magic-acts']
---

# blood_magic: Input Routing Focus

Input focus item: names a source chest (xCoord/yCoord/zCoord on the stack) and a direction; its slots are filtered by the side and take test. Hook in hooks/src/glue/routing.rs. Done: make contract-check clean for input_routing_focus.

Size: ~140k tokens.
Covers: input_routing_focus
Read first: spec Framework, Routing (common/routing)
Java: InputRoutingFocus
Files: mods/blood_magic/src/ritual/routing.rs, mods/blood_magic/hooks/src/glue/routing.rs

## Comments

### 2026-12-28T21:48:00Z · @subagent

[subagent] partial: Routing ritual AW035 (PhantomHands) registered with its layout, cost and the five output foci matching; the ritual is refused in start because the domain cannot read focus custom data. Output foci linked by click in glue.
Files: mods/blood_magic/src/ritual/routing.rs, mods/blood_magic/src/ritual/mod.rs, mods/blood_magic/hooks/src/glue/routing.rs
{"TEST": "bash scripts/qa/lint_hooks.sh blood_magic: fails in hooks glue/alchemy.rs:37 (ChemistryBlock: BlockPart), another lane; no error in routing files.", "DEFERRED": ["Routing ritual tick: the 20-tick transfer (output buffers, input buffers, insert with limit) is not implemented; start returns false so the ritual is refused.", "Sneak-click on an output focus: the Java chat message (message.routerfocus.limit) is not sent.", "Side-restricted slots (ISidedInventory canInsert/canExtract) cannot be read through the View."], "CORE-NEEDS": "rekkit_core: read a stack's custom data (xCoord, yCoord, zCoord, direction, stackLimit) in the domain crate, and item has-subtypes (Java getHasSubtypes) for the Default and MatchNBT damage check; View to expose side-restricted slots."}

### 2026-12-28T21:48:10Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.
