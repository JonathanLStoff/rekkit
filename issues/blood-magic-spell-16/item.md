---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: blood-magic-3
---

# blood_magic: spell table cast plays no fizz sound

BlankSpell.func_77659_a line 66 plays random.fizz (0.5, 0.4/(rand*0.4+0.8)) whenever the linked heart is found, also with no spell or no skull (cost 0). cast_linked in mods/blood_magic/hooks/src/glue/simple.rs plays nothing. Fix: Game::play_sound('minecraft:block.fire.extinguish') there.
