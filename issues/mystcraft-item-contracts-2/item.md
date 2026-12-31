---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: mystcraft-2-scaffold
labels:
- key:items-contract-a2
- mod:mystcraft
- role:test-smith
- step:2
- ticket
- needs-split
---

# mystcraft: Item contracts: liquid ink, decay block item

Write the contract files for liquid ink and the decay block item from the Java only. Done: contract files valid; scenarios for each attribute at its level.

Size: ~40k tokens.
Covers: liquid, decay_block
Read first: spec 4. Tools, armor, items, 6. Complete registry
Java: ItemLiquid#a, ItemDecayBlock#d
Files: planning/mods/mystcraft.contract/liquid.json, planning/mods/mystcraft.contract/decay_block.json

## Comments

### 2026-12-31T10:44:13Z · @test-smith

[test-smith] partial: Contract files for liquid and decay_block written; liquid has no scenarios (tint not observable by harness steps); decay_block sprite and block id are guesses.
Files: planning/mods/mystcraft.contract/liquid.json, planning/mods/mystcraft.contract/decay_block.json
Not run: contract-check. decay_block sprite should be the blocks.png cell for meta 2 (unstable handler texture); the block id mystcraft:unstable is assumed. No tests written.

### 2026-12-31T10:44:14Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.
