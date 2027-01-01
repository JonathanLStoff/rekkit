---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: mystcraft-2-scaffold
labels:
- key:items-contract-b2
- mod:mystcraft
- role:test-smith
- step:2
- ticket
- needs-split
---

# mystcraft: Item contracts (second pass): liquid ink, decay block item

Independent second contract for liquid ink and the decay block item, written from the Java only. Done: contract files valid; scenarios for each attribute at its level.

Size: ~40k tokens.
Covers: liquid, decay_block
Read first: spec 4. Tools, armor, items, 6. Complete registry
Java: ItemLiquid#a, ItemDecayBlock#d
Files: planning/mods/mystcraft.contract_b/liquid.json, planning/mods/mystcraft.contract_b/decay_block.json

## Comments

### 2026-12-31T10:45:29Z · @test-smith

[test-smith] partial: B contracts for liquid (tint 0x666666 meta 0, white otherwise) and decay_block (placement scenario). Tint and name-shows-handler attributes have no observable scenario.
Files: planning/mods/mystcraft.contract_b/liquid.json, planning/mods/mystcraft.contract_b/decay_block.json
ItemDecayBlock icon is side 2 of the block per meta; the meta-to-handler order is not mapped, so sprites_by_meta is not final. Outline matches Java for liquid tint and decay name. Not run: contract-check (no Rust edits, one folder only).

### 2026-12-31T20:42:07Z · @test-smith

[test-smith] partial: No files edited. Every scenarios list stays empty. Files with a stated reason (not_observable/no_scenario) were kept as written. Not verified against the spec. contract-check MOD=mystcraft: 0 problems. Open: vial.json, liquid.json, linkbook_entity.json and network_packets.json (contract_b) state no reason for empty scenarios; scenario steps not written because the step vocabulary was not read in this slice.

### 2026-12-31T20:42:07Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.
