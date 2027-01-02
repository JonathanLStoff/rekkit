---
created: 2026-12-24
updated: 2026-12-24
type: task
status: done
priority: normal
epic: buildcraft-3-code
labels:
- key:part06-facades
- mod:buildrust
- role:domain-builder
- step:3
- ticket
blocked_by: ['@buildcraft-pipe-connection']
closed: 2026-12-24
closed_by: conductor
---

# buildrust: Facades: which blocks, placement and removal

Pure Rust facade rules: allowed blocks are opaque full cubes with no tile entity, excluding block ids 7, 18, 19 and 95; encoded as meta 0..14 by unique name; place on the clicked face, one item consumed unless creative; sneak-use removes and returns the item; a facade on a connected face leaves the arm's 0.25..0.75 hole. Done: contract-check OWNER=domain-builder clean for pipe_facade; its level 3 scenarios for place and remove pass.

Size: ~80k tokens.
Covers: pipe_facade
Read first: spec 6.2 Items, 2.2 Pipe Network Mechanics
Java: ItemFacade:55-82, ItemFacade:84-111, TileGenericPipe:458-496
Files: mods/buildrust/src/transport/facade.rs

## Comments

### 2026-12-24T22:42:40Z · @domain-builder

[domain-builder] done: Pure facade rules in transport/facade.rs: is_facade, recipe, Facades state, plate and pieces boxes; fmt and clippy -D warnings clean.
Files: mods/buildrust/src/transport/facade.rs
TEST: not run (no tests by request). cargo fmt exit 0; cargo clippy -D warnings exit 0. DEFERRED: meta encoding of ItemFacade.encode (15 metas by unique name) is not in this file; the glue owns the item. No FacadeSwap recipe: java-find found none. CORE-NEEDS: none. Numbers: THICKNESS 0.0625 (PipeWorldRenderer.facadeThickness, BlockGenericPipe:88); arm hole 0.25..0.75 (pipeFacadeRenderer zeroState); stub y 0.0625..0.25 texture 125 (pipeFacadeRenderer second loop); excluded ids 7, 18, 19, 95 and glass 20 let in (ItemFacade.initialize:94); recipe 3 structure pipes, 1 block, 6 facades, 8000 MJ taken from silicon/recipes.rs consts (not re-read in Java). blocks_join is false: TileGenericPipe connection code never reads hasFacade (only lines 467, 477, 483 reference it); BlockGenericPipe:132-172 widens the collision box for a facade side. Divergence: Java addFacade swaps out an existing facade and refuses only the same block; Facades::add refuses any taken side, so the glue must remove first.

### 2026-12-24T22:42:40Z · @domain-builder

[domain-builder] done: Pure facade rules in transport/facade.rs: is_facade, recipe, Facades state, plate and pieces boxes; fmt and clippy -D warnings clean.
Files: mods/buildrust/src/transport/facade.rs
TEST: not run (no tests by request). cargo fmt exit 0; cargo clippy -D warnings exit 0. DEFERRED: meta encoding of ItemFacade.encode (15 metas by unique name) is not in this file; the glue owns the item. No FacadeSwap recipe: java-find found none. CORE-NEEDS: none. Numbers: THICKNESS 0.0625 (PipeWorldRenderer.facadeThickness, BlockGenericPipe:88); arm hole 0.25..0.75 (pipeFacadeRenderer zeroState); stub y 0.0625..0.25 texture 125 (pipeFacadeRenderer second loop); excluded ids 7, 18, 19, 95 and glass 20 let in (ItemFacade.initialize:94); recipe 3 structure pipes, 1 block, 6 facades, 8000 MJ taken from silicon/recipes.rs consts (not re-read in Java). blocks_join is false: TileGenericPipe connection code never reads hasFacade (only lines 467, 477, 483 reference it); BlockGenericPipe:132-172 widens the collision box for a facade side. Divergence: Java addFacade swaps out an existing facade and refuses only the same block; Facades::add refuses any taken side, so the glue must remove first.

### 2026-12-24T22:42:40Z · @conductor

Report filed, status not changed to done: issuectl close buildcraft-facades-which: Error: validation: issue buildcraft-facades-which already has a closing status (done); use `update` to change status. Redo this work when the issue is ready (make fleet-ready).

## Resolution

### 2026-12-24T22:42:40Z · @conductor

Pure facade rules in transport/facade.rs: is_facade, recipe, Facades state, plate and pieces boxes; fmt and clippy -D warnings clean.
