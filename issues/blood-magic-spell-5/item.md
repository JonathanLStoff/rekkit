---
created: 2026-12-28
updated: 2026-12-29
type: task
status: done
priority: normal
epic: blood-magic-3
labels:
- key:spells-spell-table
- mod:blood_magic
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@blood-magic-spell-4', '@blood-magic-contracts-5', '@blood-magic-contracts-6']
closed: 2026-12-29
closed_by: conductor
---

# blood_magic: Spell table block (BlockHomHeart, TEHomHeart)

Spell table (BlockHomHeart, a BlockContainer with TEHomHeart, 5 methods) holds the spells it is given; the spec has no section for it (its Java was not read by the spec writer): read BlockHomHeart and TEHomHeart, then write what the block holds, how it opens, what it drops and what it does with the simple spell items (the HomSpell items in spells-simple-a and -b). Register it in glue/spell.rs after the enhancement blocks. Done: make contract-check MOD=blood_magic clean for spell_table; its L1 and L3 scenarios pass. Hooks check the blood_magic: namespace first. Contract ids follow planning/mods/blood_magic.contract*/.

Size: ~110k tokens.
Covers: spell_table
Read first: spec Spell table (BlockHomHeart and TEHomHeart)
Java: BlockHomHeart, TEHomHeart
Files: mods/blood_magic/src/spell/table.rs, mods/blood_magic/hooks/src/glue/spell.rs, mods/blood_magic/content/assets/blood_magic/models/block/spell_table.json

## Comments

### 2026-12-29T23:09:05Z · @hook-engineer

[hook-engineer] partial: Spell table was already built (block, faces, link click, altar/skull lookup, cast). Fixed its fire burst trigger to flint_and_steel (was fire_charge). Four differences from the Java remain in files outside this brief (simple.rs, spell_items.rs, projectile.rs); six fire_charge inserts in two sibling contracts must change with the fix.
Files: mods/blood_magic/src/spell/table.rs, planning/mods/blood_magic.contract/spell_table.json
HOOKS: BlockPart::use_item_on (SpellTable, glue/spell_items.rs) links an unbound crystal; ItemPart::use_item (Crystal) casts through simple::cast_linked. The table does not walk the spell-block chain in the Java: TEHomHeart reads slot 0 of the four side altars and the skull above, so the new input/output states and split models do not touch it. Model is a true full cube with separate top/bottom/side textures, as the Java. It is registered in glue/spell_items.rs, not glue/spell.rs as the ticket says; left there. contract/spell_table.json was edited (one insert step) because the id in it was wrong, HomSpellRegistry registration Items.field_151033_d; the lead's brief allowed that file.
GAPS: none in the engine (level_load_chunk and Game::at exist).
CHECK: make check-mods pass; hooks and domain clippy -D warnings and fmt pass; contract-check 1 problem (teleposer, as before). Not run: agent-gate, the game.
STILL TO PLAY: every spell_table.json scenario (2 at L1, 9 at L3) and the ranged/melee/defensive/environmental cost scenarios of the nine spell_* contracts. The two sibling contracts named in the first follow_up fail until edited.

### 2026-12-29T23:16:33Z · @hook-engineer

[hook-engineer] done: Spell table finished, a-f settled. (a) Fire Burst contracts insert flint_and_steel (6 places). (b) The crystal fizzes at its holder whenever the linked block is found, also with no spell, no skull (0 LP, no error log). The simple spells' own fizz used the 1.7.10 name random.fizz, which the engine does not know, so it was silent: now minecraft:block.fire.extinguish. (c) A linked crystal casts from any open dimension and loads the chunks it reads (LevelRef::load_chunk through host.level); a dimension that is not open is refused, as DimensionManager.getWorld returning null. No horizon gap. (d) Throw carries a life: fire and ice fans 2, mud and water fans 3, holy ring 3, all other shots 600. (e) Outline, its part file and the spell_table notes updated. (f) spell_table explosion_resistance 5.0 -> 3.0.
Files: mods/blood_magic/src/spell/projectile.rs, mods/blood_magic/src/spell/impact/simple_shot.rs, mods/blood_magic/src/spell/simple/mod.rs, mods/blood_magic/src/spell/simple/earth_bender.rs, mods/blood_magic/src/spell/simple/explosions.rs, mods/blood_magic/src/spell/simple/fire_burst.rs, mods/blood_magic/src/spell/simple/frozen_water.rs, mods/blood_magic/src/spell/simple/holy_blast.rs, mods/blood_magic/src/spell/simple/lightning_bolt.rs, mods/blood_magic/src/spell/simple/teleport.rs, mods/blood_magic/src/spell/simple/watery_grave.rs, mods/blood_magic/src/spell/simple/wind_gust.rs, mods/blood_magic/src/spell/table.rs, mods/blood_magic/hooks/src/glue/simple.rs, mods/blood_magic/hooks/src/glue/spell_items.rs, mods/blood_magic/hooks/src/glue/spell.rs, mods/blood_magic/hooks/src/glue/projectile.rs, mods/blood_magic/hooks/src/glue/demon.rs, mods/blood_magic/hooks/src/glue/sigil.rs, mods/blood_magic/hooks/src/glue/weapons.rs, mods/blood_magic/content/data/blood_magic/horizon/block/spell_table.json, planning/mods/blood_magic.md, planning/mods/blood_magic.parts/spell_devices.md, planning/mods/blood_magic.contract/spell_table.json, planning/mods/blood_magic.contract/spell_fire_burst.json, planning/mods/blood_magic.contract/fire_projectile.json
The complex spell crystal had the same two gaps in the same function (Java ItemComplexSpellCrystal.func_77659_a is the same code), so it got the fizz and the cross-dimension link too. Checks: hooks clippy -D warnings and fmt clean, domain clippy and fmt clean, check-mods OK, contract-check still 1 problem (teleposer, not this ticket). Not built, not played, no tests run. Resistance: the contracts hold no resistance; the content files hold the Java's raw setResistance number (61 blocks at 5.0, demon_portal 10000, incense_crucible 1.5), while the engine wants today's scale (raw * 0.6: stone 10 -> 6). No other block of the mod with an exact vanilla counterpart was found; demon_portal's raw 10000 shows the convention. make agent-gate was not run (no test or game run allowed on this ticket). SCENARIOS STILL TO PLAY: all of spell_table.json, all of spell_fire_burst, spell_frozen_water, spell_earth_bender, spell_watery_grave, spell_holy_blast, spell_explosions, spell_lightning_bolt, spell_teleport, spell_wind_gust, fire_projectile, plus the unbound_crystal and complex_spell_crystal ones. No scenario covers a cast from another dimension or an unloaded chunk, the fizz, or the fans' short range.

## Resolution

### 2026-12-29T23:16:33Z · @conductor

Spell table finished, a-f settled. (a) Fire Burst contracts insert flint_and_steel (6 places). (b) The crystal fizzes at its holder whenever the linked block is found, also with no spell, no skull (0
