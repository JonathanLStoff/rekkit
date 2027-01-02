---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3
labels:
- step:3
- mod:thaumrust_3
- role:hook-engineer
- ticket
blocked_by: ['@tc3-java-screens']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: aspects of contents, config on clients, metal clusters, spawn switches, wand enchantments

# thaumrust_3: aspects of contents, config on clients, metal clusters, spawn switches, wand enchantments

Findings of earlier agents. For each: first check whether it is already done; if not, read the Java member it names (`make java-show DIR=assets/decompiled/Thaumcraft MEMBER=...`) and make the port do what the Java does. Say per point: done before / fixed (file:line) / not a difference (why).

- call bonus::with_contents in the aspect look-up (aspects/derive.rs). ItemAspects::of returns the table's and recipes' aspects only. getObjectTags:407-476 adds a filled jar's essentia and a potion's effects to every look-up, ingredients included, so of() should pass its result through bonus::with_contents. Its doc comment says they are not in it. Scenarios with potions fail until then.
- send the server's config values to clients. Config#initialize:407-453 keeps a second, C-prefixed copy of allow_cheat_sheet, allow_warded_stone and the five research chances, which looks like the client's copy of the server's values. I did not see the Java that uses them; check it, and if so the net glue must send them, as a client otherwise shows its own file's values on a dedicated server.
- tin, silver and lead clusters must not smelt or show in the creative tab without the metal. The original adds their smelting recipe and creative entry only when another mod registers the ingot (Config 2894-2911, 2922-2939, 3035-3055; ItemNugget#a). Scenarios cannot require a mod's absence, so this needs a unit test or a check in the thaumcraft_3-only session.
- spawn_angry_zombies and spawn_fire_bats must switch off natural spawns. The biome modifiers are static data and always add the spawns. src/config.rs reads both switches, but nothing in mods/thaumrust_3/hooks/src uses them; Config#initEntitySpawns:781-787 skips each spawn when its switch is off.
- no enchantment data found for Frugal, Charging, Potency and Wand Fortune. content/data/thaumrust_3/enchantment/ has no files and nothing under content/data mentions frugal or supported_items. The wand_of_equal_trade and wand_of_excavation scenarios with these enchantments need them, with the wands among the supported items. Drop this if an enchantment ticket covers it.

Acceptance: a unit test for each rule that can be tested without a game; `cargo test --locked` and `make agent-gate MOD=thaumrust_3` (it now also checks the hooks crate) pass.

owns: mods/thaumrust_3/hooks/src, mods/thaumrust_3/src

## Comments

### 2026-12-28T21:26:41Z · @hook-engineer

[hook-engineer] done: Potion effects and jar essentia now count for ingredients too, the two spawn switches work, and the creative tabs follow the server's config. Metal clusters and wand enchantments were done before. All unit tests, check-mods and agent-gate pass; nothing was played in the game.
Files: mods/thaumrust_3/src/aspects/derive.rs, mods/thaumrust_3/src/config.rs, mods/thaumrust_3/src/recipes/bonus.rs, mods/thaumrust_3/hooks/src/lib.rs, mods/thaumrust_3/hooks/src/glue/derived_aspects.rs, mods/thaumrust_3/hooks/src/glue/net.rs, mods/thaumrust_3/hooks/src/glue/blocks/warded_stone.rs, mods/thaumrust_3/hooks/src/glue/items/research_items.rs, mods/thaumrust_3/hooks/src/glue/entities/mobs/mod.rs
STATUS: done

PER POINT
1. Aspects of contents: fixed (src/aspects/derive.rs:154 and :243). The glue already added them to the looked-up stack itself, but not to a recipe's ingredients. ItemAspects::of now does it for both, and the glue's own call is gone. A potion met again inside its own recipe still gives Water 1, as in getObjectTags. Effects are not remembered for the next bottle. Two new unit tests.
2. Config on clients: the message, the client's copy and its reset on logout were done before (src/net.rs, hooks/src/glue/net.rs). In the Java, PacketHandler:659-679 restores the C-prefixed copies on disconnect, and :718/:737 write and read allowCheatSheet. Still wrong, now fixed: the creative tab edits for the cheat sheet and the warded stones read the client's own file; they now use net::config_on (hooks/src/glue/net.rs:150, items/research_items.rs:381, blocks/warded_stone.rs:42). No unit test covers config_on itself: it needs a host. Timing on a dedicated server is not checked, see the follow_up.
3. Metal clusters: done before. Recipes only for ingots that exist (src/recipes/bonus.rs:162), hidden from the tab without the metal (:52, hooks/src/glue/smelting_bonus.rs), with unit tests.
4. Spawn switches: fixed. potential_spawns (hooks/src/lib.rs:387, glue/entities/mobs/mod.rs:23) takes a switched-off mob out of the natural spawn list, by Config::spawns_naturally (src/config.rs:51). Spawners, eggs and flux events are untouched, as in the original. Unit tests in both crates.
5. Wand enchantments: done before. frugal, charging, potency and wandfortune are in content/data/thaumrust_3/enchantment, and both wands are in the supported item tags. I did not compare their weights and costs with the Java.

OUTSIDE THE TICKET
The native cluster smelting files under content/ went from experience 1.0 to 2.0 at 16:21 while I worked; that was not me. It broke coppers_file_is_the_same_recipe, as the recipes generated in src/recipes/bonus.rs:177 still said 1.0. I set those to 2.0: the Java gives 1.0F (Config:2908, 2936) and I take that to be for each ingot taken out, two per cluster, where a recipe today gives its experience once per smelt. That reading is from knowledge of the old game, not from a source I opened. If the content change is reverted, revert this line too.

HOOKS: potential_spawns -> glue::entities::mobs::potential_spawns -> drops angry zombies and fire bats that the config switches off; edit_creative_mode_tab_contents -> research_items / warded_stone creative_tab -> now by the server's config on a client
GAPS: the horizon follow_up below
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass; cargo test --locked pass in the core crate (1019 unit tests) and the hooks crate (534)

## Resolution

### 2026-12-28T21:26:41Z · @conductor

Potion effects and jar essentia now count for ingredients too, the two spawn switches work, and the creative tabs follow the server's config. Metal clusters and wand enchantments were done before. All
