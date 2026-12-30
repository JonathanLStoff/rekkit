---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:ent-test-mobs-a
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Contract A: Angry Zombie, Giant Angry Zombie, Wisp, Firebat

Write one contract file per id from the Java: its attributes_values (health, armour, damage) where it has them, and for every outlined attribute (thaumrust_3.features.json) at least one scenario at its level that names it in covers. Take every number from the spec sections and Java, never from the port.  Do not read the other contract folder. Done: the files follow make contract-check SCHEMA=1 and every attribute has a scenario. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play.

Size: ~148k tokens.
Covers: angry_zombie, giant_angry_zombie, wisp, firebat
Read first: spec Angry zombie entity, Giant angry zombie entity, Wisp entity, Firebat entity
Java: EntityBrainyZombie#a, EntityGiantBrainyZombie#c, EntityWisp#bn, EntityFireBat#a
Files: planning/mods/thaumrust_3.contract/angry_zombie.json, planning/mods/thaumrust_3.contract/giant_angry_zombie.json, planning/mods/thaumrust_3.contract/wisp.json, planning/mods/thaumrust_3.contract/firebat.json

## Comments

### 2026-12-28T00:13:39Z · @test-smith

[test-smith] done: Contract A for angry_zombie, giant_angry_zombie, wisp and firebat: attribute values and 23 scenarios from the Java, every outlined attribute covered at its level. The scenarios have not been played: the entities do not exist yet.
Files: planning/mods/thaumrust_3.contract/angry_zombie.json, planning/mods/thaumrust_3.contract/giant_angry_zombie.json, planning/mods/thaumrust_3.contract/wisp.json, planning/mods/thaumrust_3.contract/firebat.json
STATUS: done
TESTS: 23 scenarios added (5 angry zombie, 5 giant, 7 wisp, 6 firebat); none played in game yet. cargo test passes (1 existing test, none added).
E2E: dry-run pass. e2e-gen added nothing new. contract-check reports nothing about these four files.
UNTESTED: the angry zombie's natural spawn list and weight 6 (its spawn rule is tested through a spawner in plains, mushroom_fields and nether_wastes; a natural spawn at that weight is too rare to wait for); the giant's rare drop (thaumium ingot, carrot, potato, amber) and 15 experience, the wisp's 5 experience; baby speed x1.5; villager skins; 24 blocks as the exact upper limit of the hunt (18 is tested); damBonus and the summoned firebat's bite of 2 and 4 seconds of fire (nothing gives a summoned one a target by command); wisp bolt, firebat light and particles. Unit tests on the loot tables, biome modifiers and formulas can prove the numeric ones.
COMMAND NEEDED: list a biome's natural spawn entries (entity, weight, group size).
COMMAND NEEDED: give a summoned firebat a target.
ASSUMPTIONS for whoever plays them: NBT names are the original's (wisp Type byte = EnumTag id; firebat BatFlags byte, 1 hanging, 2 summoned). Wisp essence must show its aspect's lower-case name in the item's data; no component name is assumed. Armour 5 is vanilla 1.4.7's zombie 2 (known, not in the decompiled mod source) plus the Java's 3. Drop counts are random with bounds about 4 deviations or more from the mean.
The firebat natural spawn scenario sets gamerule spawn_mobs true and leaves it false, and paints the biome above its patch plains; both spawn scenarios use fillbiome. That scenario takes about 3000 ticks.
The firebat drops scenario and its summoned-one check are filed under 'bites, burns or blows up without breaking blocks', because the outline has no attribute for them.
The other contract folder was not opened; I did not see it. One file-name search over planning/mods/*.contract covered this folder and other mods only. Scratch files: target/fleet/progress/tc9_gen.py (generates the four files), tc9_check.py, tc9_q.py.

## Resolution

### 2026-12-28T00:13:39Z · @conductor

Contract A for angry_zombie, giant_angry_zombie, wisp and firebat: attribute values and 23 scenarios from the Java, every outlined attribute covered at its level. The scenarios have not been played: t
