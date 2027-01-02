---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: high
epic: thaumcraft-3
labels:
- step:4
- mod:thaumrust_3
- role:hook-engineer
- ticket
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: redstone dust bends to the bore, what a candle stands on, jars without crumbs

# thaumrust_3: redstone dust bends to the bore, what a candle stands on, jars without crumbs

1. **Arcane bore and its base:** redstone dust running past does not bend to them and so does not power them. `arcane_bore.rs:83` and `arcane_bore_base.rs:38` (glue) lack `should_redstone_wire_connect_to`; the Java connects (`BlockWoodenDevice:365-371`, metas 4 and 5). Do as `arcane_levitator.rs:131` does.
2. **Candles** stand on glass, ice and glowstone (glue `tallow_candle.rs:40-43`); the original refuses supports that are not solid and opaque on top. Read `BlockCandle#canPlaceBlockAt` for the exact rule and use the nearest one the engine has; the same for nitor and the markers if they use the rule.
3. **Jars:** a broken warded jar or brain in a jar throws no crumbs (`BlockJar:132-134`): `add_destroy_effects` with nothing.

Acceptance: `cargo test --locked` and `make agent-gate MOD=thaumrust_3` pass; the report writes out a contract scenario for 1 as a follow_up, plain JSON in `why`, beginning with {"name":.

owns: mods/thaumrust_3/hooks/src/glue/blocks

## Comments

### 2026-12-28T22:40:38Z · @hook-engineer

[hook-engineer] done: Dust turns to the arcane bore and its base; candles need an opaque cube, upper slab or upside-down stairs below; broken jars throw no crumbs. Tests and gates pass; not played in the game.
Files: mods/thaumrust_3/hooks/src/glue/blocks/arcane_bore.rs, mods/thaumrust_3/hooks/src/glue/blocks/arcane_bore_base.rs, mods/thaumrust_3/hooks/src/glue/blocks/tallow_candle.rs, mods/thaumrust_3/hooks/src/glue/blocks/warded_jar.rs, mods/thaumrust_3/hooks/src/glue/blocks/brain_jar.rs
STATUS: done
HOOKS: should_redstone_wire_connect_to -> Bore, Base -> dust connects on its four sides.
can_survive / update_shape -> Candle -> top is sturdy AND (the state conducts redstone, or it is an upper slab or upside-down stairs). BlockCandle#b:26-28 calls World#v; its body is vanilla and not in the decompiled mod, so that it means "solid top surface" is from knowledge of 1.4.7 and from the contract (upper slabs are allowed). Conducting redstone is the nearest engine fact for "opaque cube that gives no power"; it also refuses leaves, TNT and redstone blocks.
add_destroy_effects -> warded jar, brain in a jar -> material None.
Nitor and markers: BlockNitor and BlockMarker have no placement or support rule of their own; unchanged.
GAPS: none
CHECK: cargo test --locked (hooks: 562 passed) pass; make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass. No scenario was played, and the two in the follow_ups are untested drafts.

## Resolution

### 2026-12-28T22:40:38Z · @conductor

Dust turns to the arcane bore and its base; candles need an opaque cube, upper slab or upside-down stairs below; broken jars throw no crumbs. Tests and gates pass; not played in the game.
