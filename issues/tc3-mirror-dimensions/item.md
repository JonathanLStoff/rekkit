---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: high
epic: thaumcraft-3
labels:
- step:4
- mod:thaumrust_3
- role:hook-engineer
- ticket
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: magic mirrors in two dimensions never link, and pass nothing

# thaumrust_3: magic mirrors in two dimensions never link, and pass nothing

Seen in the game (2026-12-29): a mirror placed in the nether with a link to one in the overworld gets its own link, the overworld one gets none, so nothing passes either way. The log says `the machine at [..] was not saved: Stale`.

Cause: `Worlds::set` (`hooks/src/glue/blocks/magic_mirror.rs`) writes to a block entity of another dimension than the host's. The engine lets a hook READ another level (`host.level(dim)`, `block_entity(level, pos)`), but `replace_data` there is refused as Stale, and `host.set_block_property(pos, ..)` (the `linked` state) has no level at all: it acts on the host's own dimension, at the same coordinates.

Wanted: whatever changes a mirror in another dimension is an errand (`magic_mirror_errands.rs`), done in that level's own tick, as it already is for a partner in another part of a split level. So a place in another dimension that exists counts as away (`is_away`, `Trusting`, `may_be_elsewhere`), for:
- placing a linked mirror (`Kind::Link` / `Linked`),
- a mirror that breaks (`Kind::Unlink`),
- a stack thrown into a mirror (`Kind::Arrive`, `Back`), paid once, never doubled or lost,
- the hand mirror (`Kind::HandArrive`, `HandBack`, `Ask`).
`valid_link` in `src/magic_mirror/mod.rs` reads the partner, then clears the mirror it was asked about: reading across is fine, clearing a mirror in another dimension is not. `Worlds::set` must never write outside the host's dimension (nor set the property of the block at the same place in its own). A dimension that is not open stays as it is now (no partner).
Within one dimension nothing changes.

The original: `make java-show DIR=assets/decompiled/Thaumcraft MEMBER=TileMirror#restoreLink` (and `#invalidateLink`, `#transport`).

Acceptance: unit tests with mirrors in two dimensions of which only the ticking one can be written: placing links both; a stack goes there and one comes back, each whole and paid once; breaking one unlinks the other; `Worlds::set` for another dimension changes nothing. `make agent-gate MOD=thaumrust_3` passes. The conductor plays the game scenarios.

owns: mods/thaumrust_3/hooks/src/glue/blocks/magic_mirror.rs, mods/thaumrust_3/hooks/src/glue/blocks/magic_mirror_errands.rs, mods/thaumrust_3/hooks/src/glue/blocks/magic_mirror_transport.rs, mods/thaumrust_3/hooks/src/glue/blocks/hand_mirror_calls.rs, mods/thaumrust_3/src/magic_mirror/

## Comments

### 2026-12-29T05:51:40Z · @hook-engineer

[hook-engineer] done: A mirror in another open dimension is now changed only by an errand in that dimension's own tick; reading across stays. Unit tests and the gate pass; not yet played in the game.
Files: mods/thaumrust_3/hooks/src/glue/blocks/magic_mirror.rs, mods/thaumrust_3/hooks/src/glue/blocks/magic_mirror_errands.rs, mods/thaumrust_3/hooks/src/glue/blocks/magic_mirror_transport.rs, mods/thaumrust_3/hooks/src/glue/blocks/hand_mirror_calls.rs
STATUS: done
HOOKS: BlockPart::set_placed_by -> MirrorBlock -> posts Kind::Link when the named mirror is in another open dimension. Level tick -> magic_mirror::tick -> posts Kind::Unlink there for a broken mirror. Level tick -> magic_mirror_transport::send -> discards the item and posts Kind::Arrive; vis is paid once, at the sender. Hand mirror screen -> send_by_hand -> posts Kind::HandArrive, or breaks the link unpaid if the other mirror can be seen to be gone.
HOW: is_away is true for every place in another dimension that is open; one that is not open still has no partner. Trusting reads the partner across dimensions and marks it as reachable only by an errand. While the answer Kind::Linked is still on its way, the half-made link counts as valid, so the first mirror neither forgets it nor is taken by a third. Worlds::set does nothing outside the host's dimension, neither the data nor the `linked` property. src/magic_mirror/ needed no change: valid_link and restore are now only asked about mirrors of the host's own dimension.
TESTS: two dimensions of which only the ticking one can be written: placing links both, a stack each way whole and paid once, breaking one unlinks the other, a stack under way to a mirror that breaks comes back once, two mirrors racing for one. These run the real `work`, `trust` and transport::send over a model of the queue, not the host glue (Trusting, is_away, run). The Worlds::set test calls `write`, the function behind it, with the dimension passed in, because the engine's FakeHost has no dimension(); it checks the saved data, not the block property.
TO PLAY: both links after placing in the nether, a thrown stack each way, breaking either one, the hand mirror across dimensions, and the same with the partner's chunk unloaded.
GAPS: see follow_ups
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass

## Resolution

### 2026-12-29T05:51:40Z · @conductor

A mirror in another open dimension is now changed only by an errand in that dimension's own tick; reading across stays. Unit tests and the gate pass; not yet played in the game.
