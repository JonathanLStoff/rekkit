---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: high
epic: soul-shards-8
labels:
- ticket
- step:8
- mod:oxidized_shards
- role:hook-engineer
closed: 2026-12-28
closed_by: conductor
---

# oxidized_shards: the soul shard's tooltip lines are invisible

In the game the soul shard's tooltip shows its name and an empty box: room for the mob, "Tier: n" and "Killed: n", but no text (photo target/e2e-report/part_d1/photo_soul_low_untyped_64.png). hooks/src/shard.rs line 20 has GREY: u32 = 0xAA_AAAA. The lines' colour is packed with its opacity (crates/horizon-mod-vocab/src/hooks/item_tooltip.rs: "a colour as `rgba` packs it, u32::MAX keeps the text's own"), so this one is fully transparent.

Do: make it opaque grey (0xFFAA_AAAA, or the API's own rgba function), and add a unit test that no tooltip line's colour has opacity 0. Then look at every other colour the hooks pass to the engine for the same mistake: cage_look.rs line 25 WHITE = 0xFF_FFFF (what does its call expect: with opacity or without? say what you found), crystal.rs, forge_screen.rs, forge_glyphs.rs.

Files: mods/oxidized_shards/hooks/src. Done when: make hooks-cargo MOD=oxidized_shards CMD=test, make agent-gate and make check-mods pass. The run in the game is the conductor's; that does not make this ticket partial.

## Comments

### 2026-12-29T00:44:42Z · @hook-engineer

[hook-engineer] done: The soul shard's tooltip lines are now opaque grey (0xFFAA_AAAA), with a unit test; the mod's other colours are right as they are. Not yet seen in the game.
Files: mods/oxidized_shards/hooks/src/shard.rs
STATUS: done
HOOKS: ItemPart::tooltip (Shard) -> pushes the mob's name and the Tier/Killed lines, now built by the new function lines() and coloured 0xFFAA_AAAA. Test every_tooltip_line_is_opaque checks untyped and typed shards at 0, 64 and 1024 souls.
The engine's rgba (horizon-client-render hud/tint.rs) packs a<<24|b<<16|g<<8|r: opacity is the top byte, red the LOWEST. Grey is the same either way, but a coloured tooltip line written 0xFFRRGGBB would swap red and blue.
OTHER COLOURS, by the declarations' docs, none changed:
- cage_look.rs WHITE = 0xFF_FFFF: right, without opacity. kept_model draws 'as model_part draws the same tree: the same ... tint', and model_part documents its tint as 0xRRGGBB.
- crystal.rs: right. The block's model_part call takes the 0xRRGGBB tint; the item's SpecialModelPart.tints are ARGB and the code adds 0xFF00_0000.
- forge_screen.rs: right. Page::text adds 0xFF00_0000 to LABEL (0x40_4040); both sprite calls pass None.
- forge_glyphs.rs: passes no colour (ParticleOptions::simple).
GAPS: none
CHECK: make check-mods MOD=oxidized_shards pass; make agent-gate MOD=oxidized_shards pass; make hooks-cargo MOD=oxidized_shards CMD=test 61 passed.
The working tree also has a version change 0.1.17 -> 0.1.18 in the mod's Cargo.toml, Cargo.lock, content/horizon-mod.toml and hooks/Cargo.lock. I did not edit those by hand; it appeared during the check runs.

## Resolution

### 2026-12-29T00:44:42Z · @conductor

The soul shard's tooltip lines are now opaque grey (0xFFAA_AAAA), with a unit test; the mod's other colours are right as they are. Not yet seen in the game.
