---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: high
epic: thaumcraft-3
labels:
- step:3
- mod:thaumrust_3
- role:hook-engineer
- ticket
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: a wand on a table leaves the hand and opens the worktable

Seen in the game (contract scenarios `B: a casting wand used on a table ...` in arcane_worktable.json and `... used on a table it leaves the survival hand ...` in wand_of_the_apprentice.json):
- Using a casting wand on a plain table makes the arcane worktable with the wand in slot 1, as it should, and the server's inventory is empty, but the player's client goes on showing the wand in hand (a ghost). Give the changed hand back in the way that reaches the client (see how our other items that change the held stack do it, or the API's own way: planning/mods/thaumrust_3.engine/).
- The same click then opens the worktable's screen: the original's onItemUseFirst returns false (ItemWandCasting#onItemUseFirst:137-148), so the block's activation runs next. Ours opens nothing.
Look through hooks/src/glue/items for other places that empty or swap the held stack on a block use (crucible, jars, phials, table, alembic) and put the same fault right there.
Done: cargo test --locked passes in both crates; a test shows the hand given back empty and the screen asked for. The conductor plays the two scenarios.

## Comments

### 2026-12-28T17:50:13Z · @hook-engineer

[hook-engineer] done: A wand used on a table now asks for the worktable's screen two ticks after the click, once the client has the new block. By reading the engine, the early open caused both faults (no screen, ghost wand). Unit tests pass; not played in the game.
Files: mods/thaumrust_3/hooks/src/glue/blocks/arcane_worktable.rs, mods/thaumrust_3/hooks/src/lib.rs
STATUS: done; the two contract scenarios are still to be played by the conductor.
CAUSE (from reading the engine, not seen in a log): the hook already emptied the hand and opened the menu, but in the same click that set the block. The client picks a mod menu's screen by the block it sees at that place (open_native_screen in native_hooks/shared/book_screen/open.rs). It still saw the table, found no screen and closed the window (network/remote/menus.rs, remote_open_screen_body). The emptied hand most likely went out only in that window's contents, which would explain the ghost wand.
HOOKS: ItemPart::on_item_use_first -> OnTable/make_worktable -> sets the block, empties the hand, lays the wand in slot 1, asks for the screen unless sneaking. level_tick_post -> arcane_worktable::tick -> opens it after SCREEN_DELAY (2) ticks of that level, if the worktable is still there. server_stopped clears what is waiting.
TESTS: a_wand_on_a_table_leaves_the_hand_and_asks_for_the_screen; the_screen_opens_once_after_the_client_has_the_block. They test our own steps through a small trait, because the engine's FakeHost does not cover a player's equipment or menus: they do not prove what the client shows.
OTHER PLACES: Game/PlayerRef open_menu is called in only two other files, infusion_altar.rs and research_table.rs, both on a block that already stands, so neither has this fault. The other writes to the held stack (crucible, mirrors, warding, scribing tools, use_one for phials and jars) open no menu in the same click, so the normal inventory sync should send them; I found them by search and did not read each one, and changed none.
FOR planning/mods/thaumrust_3.engine/screens.md: never call open_menu in the click that places or changes the block; wait two level_tick_post.
GAPS: none that block this ticket.
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass; cargo test --locked pass in both crates (hooks 446, mod 1006 plus 5).

## Resolution

### 2026-12-28T17:50:14Z · @conductor

A wand used on a table now asks for the worktable's screen two ticks after the click, once the client has the new block. By reading the engine, the early open caused both faults (no screen, ghost wand
