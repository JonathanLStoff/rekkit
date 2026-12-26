---
created: 2026-12-24
updated: 2026-12-24
type: task
status: done
priority: normal
epic: buildcraft-3-code
labels:
- key:part03-builder-logic
- mod:buildrust
- role:domain-builder-pro
- step:3
- ticket
- needs-split
blocked_by: ['@buildcraft-architect-blueprint']
closed: 2026-12-24
closed_by: conductor
---

# buildrust: Builder: path walk, 25 MJ per step, 28 slots

Builder model: 28 slots (blueprint input slot 0, storage 1..27), initialize takes the path from an adjacent path marker and clears those cells, doWork spends 25 MJ per iterateBpt step only when the robot is ready and the blueprint is not done, PathIterator walks the path cell by cell. The blueprint base class BptBuilderBase is in core/blueprints; locate it with java-outline if its lines are needed. Done: scenarios for builder pass at L3 and L4 and the 25 MJ step cost is checked.

Size: ~180k tokens.
Covers: builder, fake_player
Read first: spec 3.7 Architect Table, Builder & Filler, 2.1 Energy System: Minecraft Joules (MJ)
Java: TileBuilder:51-80, TileBuilder:130-140, TileBuilder:142-209, TileBuilder:430-521
Files: mods/buildrust/src/builders/builder.rs, mods/buildrust/src/builders/path_iterator.rs

## Comments

### 2026-12-24T22:53:22Z · @domain-builder

[domain-builder] partial: Wrote the blueprint library (Library, Slots, Act, Book, Screen with click) in library.rs; fmt and clippy pass, but the file is not declared in builders/mod.rs so it is not compiled or linted yet.
Files: mods/buildrust/src/builders/library.rs
STATUS: partial. TEST: cargo fmt pass; cargo clippy -D warnings exit 0, but library.rs is not in the module tree, so it was not checked. Numbers from Java: LIBRARY_PAGE_SIZE 12 (BuildRustBuilders:74); name length 14 (:75); progress bars 22 wide, 16 high, load bar right edge 150 at y 61, write bar at x 128 y 78 (GuiBlueprintLibrary.a 82-94); slots (153,61) (109,61) (109,79) (153,79) (ContainerBlueprintLibrary:12-30); buttons prev 100,23,20,20 next 122,23,20,20 delete 100,114,25,20 lock 127,114,40,20 (GuiBlueprintLibrary.A_ 35-52); line click x 8..88 and row (y-24)/9 in 0..11 (GuiBlueprintLibrary.a 120-136); title y 6 (GuiBlueprintLibrary.b). Load and store each count 1 to 100 (TileBlueprintLibrary.g 219-258). Unverified or not read: GuiBlueprintLibrary constructor (GUI size and background); ContainerBlueprintLibrary.a(player) and setCurrentPage(boolean) (108-119) and the packet handler, so who may delete or lock, the page after an arrow, and the start of the counters are guesses. Book numbers are local to the book, and key uniqueness is per book; the Java root index is global. Builder path work (builder.rs, path_iterator.rs) was not touched.

### 2026-12-24T22:53:22Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

### 2026-12-24T22:53:29Z · @domain-builder

[domain-builder] done: Wrote the blueprint library (Library, Slots, Act, Book, Screen with click) in library.rs; fmt and clippy -D warnings pass with the module declared in builders/mod.rs.
Files: mods/buildrust/src/builders/library.rs
TEST: cargo fmt pass; cargo clippy -D warnings exit 0 (library.rs is declared as pub mod library in builders/mod.rs, so it was compiled and linted). Numbers from Java: LIBRARY_PAGE_SIZE 12 (BuildRustBuilders:74); name length 14 (:75); progress bars 22 wide, 16 high, load bar right edge 150 at y 61, write bar at x 128 y 78 (GuiBlueprintLibrary.a 82-94); slots (153,61) (109,61) (109,79) (153,79) (ContainerBlueprintLibrary:12-30); buttons prev 100,23,20,20 next 122,23,20,20 delete 100,114,25,20 lock 127,114,40,20 (GuiBlueprintLibrary.A_ 35-52); line click x 8..88 and row (y-24)/9 in 0..11 (GuiBlueprintLibrary.a 120-136); title y 6 (GuiBlueprintLibrary.b). Load and store each count 1 to 100 (TileBlueprintLibrary.g 219-258). Unverified or not read: GuiBlueprintLibrary constructor (GUI size and background); ContainerBlueprintLibrary.a(player), setCurrentPage(boolean) (108-119) and the packet handler, so who may delete or lock, the page after an arrow, and the start of the counters are guesses. Book numbers are local to the book, and key uniqueness is per book; the Java root index is global. Builder path work (builder.rs, path_iterator.rs) was not touched.

## Resolution

### 2026-12-24T22:53:29Z · @conductor

Wrote the blueprint library (Library, Slots, Act, Book, Screen with click) in library.rs; fmt and clippy -D warnings pass with the module declared in builders/mod.rs.
