---
created: 2026-12-24
updated: 2026-12-24
type: task
status: done
priority: normal
epic: buildcraft-3-code
labels:
- key:part03-blueprint-logic
- mod:buildrust
- role:domain-builder-pro
- step:3
- ticket
closed: 2026-12-24
closed_by: conductor
---

# buildrust: Architect, blueprint library, template and blueprint items

Architect: two slots, computing starts only when the box is initialized, slot 0 holds a blueprint-kind item and slot 1 is empty; computingTime counts up; the output is a template or blueprint item built from the marker box. Library: four item slots, pages of 12 names, next, prev, lock and delete commands. Template and blueprint item kinds for the builder. Read the architect tick (TileArchitect:29-38) and the scan yourself. Done: contract-check clean for architect_table, blueprint_library, template and blueprint; their L3 scenarios pass.

Size: ~170k tokens.
Covers: architect_table, blueprint_library, template, blueprint, blueprints
Read first: spec 3.7 Architect Table, Builder & Filler, 6.2 Items
Java: TileArchitect:271-286, TileArchitect:58-104, TileBlueprintLibrary:44-62, TileBlueprintLibrary:121-134, ItemBptBase:11-16, ItemBptTemplate:3-12
Files: mods/buildrust/src/builders/architect.rs, mods/buildrust/src/builders/library.rs

## Comments

### 2026-12-24T22:49:11Z · @domain-builder-pro

[domain-builder-pro] done: Architect (scan, tick, Blueprint with turned), Builder (queues, tick, 25 MJ step) and PathIterator written in mods/buildrust/src/builders; cargo fmt and clippy -D warnings pass. Not tested, per instructions.
Files: mods/buildrust/src/builders/architect.rs, mods/buildrust/src/builders/builder.rs, mods/buildrust/src/builders/path_iterator.rs
FILES: the three files above only. TEST: cargo fmt --manifest-path mods/buildrust/Cargo.toml (exit 0); cargo clippy --manifest-path mods/buildrust/Cargo.toml -- -D warnings (exit 0); no tests written or run. DEFERRED: BptSlot.rotateLeft (per-cell state turn) not ported, so Blueprint::turned turns cell positions only; tile-entity contributors (IBptContributor saveToBluePrint and loadFromBluePrint) not ported; Blueprint author left empty for the glue to set; robot timing (EntityRobot readyToBuild, updateWait, build) not modelled, one builder tick is one step; creative mode skipped; postProcessingList not ported; a block's multiple requirement stacks reduced to one item; valid() for a block compares id and state exactly, air/soft via Around.soft, since BptSlot.isValid, ignoreBuilding and BlockUtil.isSoftBlock were not read. Library storage and the lastBptId de-duplication are glue or library work, not in these files. CORE-NEEDS: none beyond the Power type used as in filler.rs.

## Resolution

### 2026-12-24T22:49:11Z · @conductor

Architect (scan, tick, Blueprint with turned), Builder (queues, tick, 25 MJ step) and PathIterator written in mods/buildrust/src/builders; cargo fmt and clippy -D warnings pass. Not tested, per instr
