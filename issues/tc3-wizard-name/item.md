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
- role:content-author
- ticket
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: the wizard's trade window shows a raw key instead of his name

# thaumrust_3: the wizard's trade window shows a raw key instead of his name

Seen in the game: a villager with the profession `thaumrust_3:wizard` is titled `entity.minecraft.villager.thaumrust_3:wizard - Novice` in the trade window and in command replies. No language file has the key.

1. Add `"entity.minecraft.villager.thaumrust_3:wizard": "Wizard"` to `content/assets/thaumrust_3/lang/en_us.json` (that is the key the engine asks for, exactly as written, with the colon).
2. Look for other names a player can see that have no entry: every enchantment (`enchantment.thaumrust_3.<id>`), mob (`entity.thaumrust_3.<id>`), mob effect, damage type (`death.attack.<message_id>` and its `.player` form), sound subtitle named in `sounds.json`, creative tab, and each `translate` key in our item, structure and advancement files. Write one small unit test beside the mod's other content tests that fails when one of these has no entry, the wizard's included.

Acceptance: `make agent-gate MOD=thaumrust_3` and `make check-mods MOD=thaumrust_3` pass; the report lists the keys that were added.

owns: mods/thaumrust_3/content/assets/thaumrust_3/lang/en_us.json, mods/thaumrust_3/tests/, mods/thaumrust_3/src/lib.rs

## Comments

### 2026-12-29T05:29:15Z · @content-author

[content-author] done: Added the wizard's name to the language file, the only missing entry of the kinds the ticket lists, and a unit test that fails when one is missing.
Files: mods/thaumrust_3/content/assets/thaumrust_3/lang/en_us.json, mods/thaumrust_3/tests/names.rs
STATUS: done. KEYS ADDED (1): entity.minecraft.villager.thaumrust_3:wizard = "Wizard". COUNTS: blocks 0, items 0, recipes 0, loot tables 0, lang keys 1. CHECK: make check-mods pass, make contract-check OWNER=content-author pass, make agent-gate pass (exit 0). Already had entries: 6 enchantments, 18 entity types, the sound subtitles, the creative tab. The mod has no mob effect, damage type or advancement files; the test covers effects and damage types if they are added. The test reads the profession id from hooks/src/glue/worldgen/villager.rs (const WIZARD); it was seen to fail with the wizard's entry removed. The test does not read the two structure .nbt files (no gzip dependency): checked once by hand, neither has a translate key or a CustomName. Not checked in the running game. MISSING: none.

## Resolution

### 2026-12-29T05:29:15Z · @conductor

Added the wizard's name to the language file, the only missing entry of the kinds the ticket lists, and a unit test that fails when one is missing.
