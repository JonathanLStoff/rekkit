---
created: 2026-12-31
updated: 2026-12-31
type: bug
status: fixed
priority: normal
epic: openblocks-4-check
closed: 2026-12-31
closed_by: conductor
---

# openblocks: the info book's page of the fan, auto anvil, sprinkler and vacuum hopper has no turning picture

## Description

## Comments

### 2026-12-31T15:47:58Z · @domain-builder-pro

[domain-builder-pro] done: Every one of the info book's 42 pages shows its thing, turning, as its item model; on the build before, six pages were empty. Long texts wrap as the original's font does, video links follow the game's language, the sleeping bag sends the game's own bed messages. Last build native-050b304-1439443404e5.
Files: mods/openblocks/hooks/src/gadgets/info_book_picture.rs, mods/openblocks/hooks/src/gadgets/info_book_screen.rs, mods/openblocks/hooks/src/gadgets/mod.rs, mods/openblocks/hooks/src/lib.rs, mods/openblocks/src/gadgets/info_book.rs, mods/openblocks/src/gadgets/info_book_screen.rs, mods/openblocks/src/sleep/sleeping_bag.rs, mods/openblocks/content/assets/openblocks/lang/en_us.json, planning/mods/openblocks.contract/zz_book.json
STATUS: done. BUILDS: 2 (native-050b304-907b05eaae03, then native-050b304-1439443404e5, the last; both hold the switches agent's code as it stood then).
TEST: make agent-gate MOD=openblocks passed; make hooks-cargo clippy --all-targets -D warnings clean; the changed .rs files are formatted.
1 PICTURES: a barrier in the screen's scene carries a block entity of our own that draws the stack with the engine's draw.item, so every kind of item model works (elements, flat, special, in code) and no model is read or turned into quads by us. One way for all 42 pages (hooks gadgets/info_book_picture.rs). If the scene fails or the item has no model, the page shows the still item_stack and the log says so once; a model that exists but has no faces is not noticed there, only by the trial. The flat pictures of five layers are gone.
EMPTY BEFORE, seen on build native-data-fe6d63687aa7: autoanvil, fan, paintmixer, sprinkler, tank, vacuumhopper. Also wrong before: sky grey instead of the sky's colour.
2 SEEN: all 42 pages as contact sheets (runs bk2, bk8). Every picture is whole and inside its place, cubes as large as before. devnull is an open box seen from inside, luggage the chest on legs: the original's item renderers do that. Small in their place as their models are: path, xpdrain, sprinkler, vacuumhopper, xpshower.
SHADES: items without, as in the original. Blocks keep their shades; the original draws them without (follow-up).
3 TRIALS (zz_book.json): fan at two moments; all pages. Both pass on the new builds and fail on the old one (run bk7; it reached its time limit at the vacuum hopper). After the last run only the least change per page was lowered from 500 to 200 pixels, since the xp shower is tiny from its end; an empty page changes 0.
4 RUNS on the last build: bk3 (three older drawn info_book scenarios and the fan pass; the time limit cut the 42 pages off), bk8 (42 pages pass), bk5 (10 without a window pass: info_book, sleeping_bag, bk fix), bk9 and bk10 (right click opens the book, book stays in hand) pass. bk6 in Chinese: 3 of 3 pass. bk4 played nothing (wrong option).
5 WRAPPING: as listFormattedStringToWidth, with unit tests; seen in Chinese (target/e2e-report/part_bk6/photo_m1.png). A closing bracket may begin a line, as with the original's rule. English pages looked at: fine. Other languages not played.
6 TABS AND TITLES: nothing changed. The original sticks out too: GuiComponentTab has a fixed 100 px; the tab's GuiComponentLabel(x, y, text) takes the text's own width as its limit, so it neither wraps nor is cut; BaseGuiContainer#func_146979_b centres the title without a limit. The same holds for the title of a page in the book.
7 VIDEO LINKS: the game's language in the spelling en_US / de_DE; unit test, no link opened.
8 SLEEPING BAG: block.minecraft.bed.no_sleep and .not_safe; our two keys are out of en_us.json. Played: both messages come (bk5).
UNPROVEN: the still picture as fallback was never needed in a run; the video link with the real client's language.

## Resolution

### 2026-12-31T15:47:58Z · @conductor

Every one of the info book's 42 pages shows its thing, turning, as its item model; on the build before, six pages were empty. Long texts wrap as the original's font does, video links follow the game's
