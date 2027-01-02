---
created: 2026-12-24
updated: 2026-12-24
type: task
status: done
priority: normal
epic: buildcraft-3-code
labels:
- key:part03-filler-logic
- mod:buildrust
- role:domain-builder
- step:3
- ticket
- needs-split
closed: 2026-12-24
---

# buildrust: Filler: pattern steps, 25 MJ per block, pattern registry

Filler model: 36 slots (pattern grid 0..8, storage 9..35), doWork takes the first stack from slot 9, each block step costs 25 MJ and repeats while stored energy is at least 25, done when the pattern iterator returns true. Six patterns (fill all, pyramid, flattener; stairs, walls and remover are read by this agent from their Java) implement one block per step. Registry: 3x3 shaped recipes map to the pattern id. Done: scenarios for filler and filler_patterns pass at L3 and L4; the seventh pattern is resolved or listed as open.

Size: ~150k tokens.
Covers: filler, filler_patterns
Read first: spec 3.7 Architect Table, Builder & Filler
Java: TileFiller:45-64, TileFiller:83-116, TileFiller:126-153, FillerFillPyramid:8-42, FillerFillAll:8-16, FillerFlattener:10-63, FillerRegistry:12-65
Files: mods/buildrust/src/builders/filler.rs, mods/buildrust/src/builders/filler_patterns.rs

## Comments

### 2026-12-24T22:05:52Z · @domain-builder

[domain-builder] partial: Filler patterns (six classes, 3x3 recipes, one step per block) and the filler's tick with 25 MJ per placed or broken block; the tile wiring and the block-id mappings are unverified.
Files: mods/buildrust/src/builders/filler_patterns.rs, mods/buildrust/src/builders/filler.rs
TEST: not run (the brief and user said no test suite); cargo fmt ran; cargo clippy --manifest-path mods/buildrust/Cargo.toml -- -D warnings exits 0.
DEFERRED: Loop mode (lastMode, forceDone) not modelled; fillerDestroy is the caller's choice between breaking and destroying a Break step; the 1.2.5 drain of energy while done is not reproduced (energy is spent only on a placed or broken block, per the contract).
SIGNATURE: next() takes an extra base: [i32;3] (the filler's own position) because pyramid and stairs read TileFiller's x, y, z; the brief's signature lacked it.
TICK: Filler::tick returns one Act per call; the caller applies it and ticks again while it gets Place or Break (the Java recursion while energy >= 25). A Place with no stack returns Idle without spending.
JAVA: semantics follow the assets/decompiled/buildrust copies (FillerPattern.fill returns found). The mcpc1.2.5-r8 copies of FillerFillPyramid/Stairs invert that check; not followed.
RECIPES: matched as exact 3x3 shapes; ShapedPatternRecipe.matches was not read, so an offset match in the original is not confirmed.
MAPPINGS (inferred): amq.ao -> minecraft:bricks (BRICK), amq.P -> minecraft:glass (GLASS). Both are guesses from the field names, the only two blocks in the registrations; Flattener and Remover use them with the shapes from BuildRustBuilders.loadRecipes.
PATTERNS: six registered, FillAll, Flattener, Remover, FillWalls, FillPyramid, FillStairs; no seventh.

### 2026-12-24T22:05:52Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.
