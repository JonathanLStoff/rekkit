---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:gadgets-brick-key
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-scaffold-openblocks', '@openblocks-dropped-brick']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Brick key binding B and BOO event

The key mapping openblocks.keybind.drop_brick (key 48), edge-triggered; sends the BOO event when nasty stuff is allowed. Done: L1 and L3 scenarios for brick_key pass.

Size: ~50k tokens.
Covers: brick_key
Read first: spec brick_key
Java: KeyInputHandler#onKeyInput
Files: mods/openblocks/src/gadgets/brick_key.rs, mods/openblocks/hooks/src/gadgets/brick_key.rs

## Comments

### 2026-12-30T08:36:44Z · @domain-builder

[domain-builder] done: Key B drops a brick, once for each press, when people are not serious; the engine's emote wheel gives way then
Files: mods/openblocks/src/gadgets/brick_key.rs, mods/openblocks/hooks/src/gadgets/brick_key.rs, mods/openblocks/hooks/src/lib.rs
STATUS done. Mapping drop_brick (label openblocks.keybind.drop_brick, category openblocks.keybind.category, default B), payload openblocks:player_action. Runs g2h and g2i, see the proof build in the report of openblocks-dropped-brick: one press held for 30 ticks counts once, a tap counts once. Run g2h: with the default settings B still opens the emote wheel and drops nothing. The engine opens its emote wheel with B too: where the key does something, the opening is cancelled (screen_opening), else the wheel hid the press. This works when our key is a letter or a digit. With doItWhileTyping the key also works over an open screen (seen in g2b: the press over the emote wheel counted). DEFERRED: nothing. cargo test (domain crate): 211 pass; clippy of the domain crate clean; clippy of the hooks crate names nothing in gadgets (one error stands in src/xp/xpdrain.rs:30, type_complexity, the xp agent's file).

## Resolution

### 2026-12-30T08:36:44Z · @conductor

Key B drops a brick, once for each press, when people are not serious; the engine's emote wheel gives way then
