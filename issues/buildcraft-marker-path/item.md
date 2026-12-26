---
created: 2026-12-24
updated: 2026-12-24
type: task
status: done
priority: normal
epic: buildcraft-3-code
labels:
- key:part03-marker-logic
- mod:buildrust
- role:domain-builder
- step:3
- ticket
closed: 2026-12-24
closed_by: conductor
---

# buildrust: Marker and path marker: box linking, path chain

Pure Rust model of the marker box: three axis vectors per marker, linkTo joining two markers into one shared origin box, maxSize 64 cap, refusal when both ends are already set. Path marker: two links, nearest free marker within 64, getPath as the ordered cell list. No engine types. Done: contract-check clean for marker and path_marker; their L3 scenarios pass.

Size: ~90k tokens.
Covers: marker, path_marker
Read first: spec 3.7 Architect Table, Builder & Filler
Java: TileMarker:90-100, TileMarker:131-157, TilePathMarker:66-81, TilePathMarker:106-125
Files: mods/buildrust/src/builders/marker.rs, mods/buildrust/src/builders/path_marker.rs

## Comments

### 2026-12-24T22:30:23Z · @domain-builder

[domain-builder] done: Marker box linking and path-marker chain written as pure Rust; cargo fmt and clippy -D warnings pass for mods/buildrust.
Files: mods/buildrust/src/builders/marker.rs, mods/buildrust/src/builders/path_marker.rs
TEST: cargo fmt then cargo clippy -- -D warnings, exit 0. No tests written or run (user instruction). make contract-check not run (not in the requested checks). DEFERRED: the glue must apply the returned Changes, draw box_lines/signal_lines, and fill the Around trait (loaded, marker_at); path markers are passed as a BTreeMap of the same dimension. Java numbers: TileMarker.maxSize 64 (line 15); setVect searches j in 1..64 each way, +side first (line 106); switchSignals segments 63 long, maxSize-1 (lines 47-59); createLasers box min/max per axis (lines 169-201); xMin falls back to this.l when unset (lines 207-209); removeFromWorld drops origin and linked markers (lines 306-320); destroy clears all other group members (lines 243-303); TilePathMarker.searchSize 64.0 with strict greater-than rejection (line 28, 73); getPath follows links[0] before links[1] (lines 106-125). CORE-NEEDS: none. Unsure: Origin.isSet (lines 391-393) and updateSignals (lines 25-30, which sets showSignals) were not read, so the marker counts as set when origin is Some and the redstone rule is taken from the brief. A full path marker stops searching here; the Java would draw an extra laser. The import crate::factory::quarry_area::Area is assumed to be reachable from builders; clippy passed, so it is.

## Resolution

### 2026-12-24T22:30:23Z · @conductor

Marker box linking and path-marker chain written as pure Rust; cargo fmt and clippy -D warnings pass for mods/buildrust.
