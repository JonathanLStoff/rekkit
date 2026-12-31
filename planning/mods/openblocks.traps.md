# OpenBlocks: traps in the code

The code holds no comments (AGENTS.md). Read this before simplifying a file named here: each line is something that looks wrong or needless and is right. Taken from the comments of 2026-12-31; the full comments are in Git before that change (`git show d1eedd9a6:mods/openblocks/...`).

Engine and game:
1. hooks/src/crane/carried.rs `BLOWN`: blocks an explosion reached drop their contents in their next tick; in the same tick the explosion destroys the drops too.
2. hooks/src/crane/carried.rs tick, crane/draw_carried.rs, world/projectile_look.rs, xp/xp_orb_look.rs, glider/entity.rs: the `let` that takes something out of a static Mutex is its own statement on purpose; inlined into the `if`/`for` the lock is held while the game is asked and the hook deadlocks. `crane/magnet.rs cranes()` likewise: never held across a call to the game.
3. hooks/src/world/acts.rs `machines().waiting.remove`: an act may wake another machine or itself, so the lock is free before the acts run. Acts wait for the end of the level's tick: the engine refuses a stand-in's action during a player's turn, and a block's own hook cannot drop an item (simple/later.rs too).
4. hooks/src/xp/tank.rs `DARK`: a tank's light is looked at after its tick; during it the level does not have the block entity and the tank reads as empty.
5. hooks/src/egg/mini_me_ai.rs and luggage/mob.rs: the mod's own behaviour runs in the mob's tick, not as goals; a mob built on another thread (a loaded chunk) gets no goals from a mod.
6. hooks/src/glider/entity.rs `carry`: the server only pushes the glider (no teleport or turn of a mod's entity), as a point, because its full box hangs on ceilings; motion is the client's, a server motion each tick jerks.
7. hooks/src/crane/draw_carried.rs, world/projectile_look.rs, xp/xp_orb_look.rs: the engine draws no entity type of a mod, so an unsaved display entity follows each; if it cannot be made unsaved it must go, or it stays in the save for ever.
8. hooks/src/eye/golden_eye_render.rs, maps/cartographer_draw.rs: same reason, drawn as part of the world; a registered entity renderer is never asked.
9. hooks/src/**/render `.optional()` on pipelines and textures: a resource pack without the picture must not stop the game.
10. hooks/src/imaginary/item.rs `use_on`: every branch ends the click; after `Pass` the engine places a plain block itself.
11. hooks/src/imaginary/targeting.rs: a player's own view of the blocks is sent again after every change and click, because the engine sends the world's state then; `client_set_block` changes the picture alone, not the collision.
12. hooks/src/simple/ropeladder.rs `player_tick_pre`: the engine keeps ONE set of pass-through boxes for a player and each call replaces it; anything else that lets players through blocks adds its boxes there. At most 64 boxes.
13. hooks/src/gadgets/devnull.rs `Waiting`, guide/builder.rs `Waiting`: an item with block data is placed at the end of the level's tick; the engine refuses an item's use during a player's turn.
14. hooks/src/gadgets/devnull.rs `ENDED`: the engine uses the item in the air after every click on a block by a player who may not build; the noted time stops the screen from opening then.
15. hooks/src/gadgets/brick_key.rs `screen_opening`, `is_held`: the emote wheel is on the same key and would hide the press; the engine reports the key as up while a screen is open.
16. hooks/src/base/click.rs: without the client-side answer the off hand acts too (a torch at each machine that is opened); paint/squeegee.rs the same.
17. hooks/src/base/search_tab.rs `as_written`: the engine compares tab stacks number type by number type; whole numbers in a file are bytes, the engine hands out floats, so the stack is rebuilt as the file has it.
18. hooks/src/transport/elevator.rs `modify_default_components`: the white elevator needs colour 0 as a default component, or it does not stack with one that has it written down, nor craft the rotating one.
19. hooks/src/decor/donation_station.rs, paint/drawing_table_screen.rs, redstone/bigbutton.rs: the `nbt` insert at placing looks useless; the engine gives a new block entity its slot only with its first written tick.
20. hooks/src/death/drops.rs `player_died`: the cause is taken before the message; for `/kill` only this event names it, later the last blow would be named.
21. hooks/src/luggage/drop.rs `is_picture`: the pickup picture of an item lives one tick; kept or protected, it duplicates the luggage.
22. hooks/src/machines/autoenchantmenttable.rs power of shelves: the `or_else` stays; the engine gives no answer while a mod gives blocks a power of their own.

Order (nothing twice, nothing lost):
23. hooks/src/xp/xp_orb_no_fly.rs, world/projectile.rs, machines/vacuumhopper.rs, xp/xpdrain.rs, world/block_placer.rs: the entity or slot is emptied first and the goods are given after; the other way round another tick takes them twice.
24. hooks/src/gadgets/info_book_join.rs: the "has it" flag is written before the book is given, or a failed write gives a book at each join.
25. src/maps/data.rs `create`: the index is saved at once; after a crash the number could go to a second map. `rebuilt` skips no unreadable file's number for the same reason.
26. src/maps/data.rs `group(..).maps.get_mut` and hooks/src/maps/builder.rs `drop(record)`: two owners of a record mean a full copy for each change.
27. hooks/src/enchant/last_stand.rs `settle`: also runs before a player leaves, or the save was free.
28. hooks/src/sleep/sleeping_bag.rs: the sleep timer is set to 0 (a sleep just ended would count) and the time-since-rest statistic is reset (else phantoms).

Numbers that look wrong and are right:
29. src/enchant/explosive.rs `LATE` = 0.546 + 0.09: the push reaches the player one tick late; this keeps the landing place.
30. src/machines/sprinkler_render.rs and src/xp/xpshower_render.rs: more particles than meant (one in four, one in two), because the engine leaves a third of them out.
31. src/gadgets/slimalyzer.rs `checked_add(9)`, src/machines/autoenchantmenttable_render.rs `(0..64)`: the first drops the uneven end of the random range, the second bounds a reroll that may never end.
32. src/world/cannon.rs: shots land about a tick early and short of the target by design (flight time is reckoned with 0.002 s, the fall has 0.02 s); the test pins it.
33. hooks/src/world/projectile.rs / src/world/projectile.rs `falls`: no drag in the air; hooks/src/luggage/drop.rs `FOREVER` = -32768 is the age that never expires.
34. src/xp/liquid_xp.rs `experience_for_level`: the old level curve on purpose, the tanks' sizes come from it; today's player levels are asked of the engine.
35. src/decor/sky_draw.rs `MOST` = 3072: the engine draws 4096 such faces a view for all mods together. src/death/search.rs `MOST` = 32 and the guide's 128: larger freezes the game.
36. hooks/src/decor/trophy_behaviour_enderman.rs `y + 0.9`: lower, the pearl hits the trophy itself. hooks/src/xp/xpshower.rs: the orb starts below the block for the same reason.
37. src/maps/hologram.rs `INSIDE`, src/paint/canvas_draw.rs `BEFORE`, src/world/cannon_render.rs -0.01: small offsets against flicker and bleeding, not rounding noise.

Settings and files:
38. src/base/config.rs: ask `settings()` each time and keep no value in a static, block entity or item (`Live` keys change in a running game); a parsed list is kept beside the text it came from. A bad file while the game runs keeps the running values. The limits of the sprinkler's range, `xpToLiquidRatio` and the rates stop crashes (0 = never).
39. hooks/src/decor/trophy_item_models.rs: the trophy item models are written by a test: `make hooks-cargo MOD=openblocks CMD="test write_the_item_models -- --ignored"` with ENTITY_MODELS (the game's `entity-models.json`) and ITEM_MODELS (`content/assets/openblocks/models/item/trophy`); run it after a change of a pose or a new game version.
40. tests/creative_tab.rs `with_data`: component data in the tab file is never a text (`"{Scale:2b}"`): the game keeps it as a text and the item finds nothing in it. `item.openblocks.<block>` keys must not exist: they are asked before `block.` and hide the block's name.
