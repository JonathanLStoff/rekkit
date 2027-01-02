---
created: 2026-12-30
updated: 2026-12-30
type: bug
status: fixed
priority: normal
epic: openblocks-3-code
closed: 2026-12-30
closed_by: conductor
---

# openblocks: a carried block must be as dark as its place, not always bright

## Description

## Comments

### 2026-12-31T03:12:44Z · @conductor

The outline read renderBlockAsItem's 1.0F as full brightness; it is the colour factor. The game sets the light of the entity's own place before its renderer (RenderManager), and neither EntityBlock nor EntityMountedBlock overrides getBrightnessForRender. So the block_display must not get 'brightness'.

### 2026-12-31T03:54:08Z · @domain-builder-pro

[domain-builder-pro] done: A carried block is as dark as its place: its block_display has no brightness of its own any more
Files: mods/openblocks/hooks/src/crane/draw_carried.rs, planning/mods/openblocks.contract/zz_left.json
STATUS done. Passed in ffm (final build, native-050b304-1f60dcedb755), ffk and ffe: "ff4 fix a carried block is as dark as its place at night, and lit by a torch beside it". I looked at both photos of ffe: dark blue at night like the floor, light with the torch. "a carried block is seen on the magnet ..." passed in ffk (build before, same crane code). I did not play the light scenario against the old code. Carried block is white concrete, not stone, so that the brightness is easier to measure. DIFFERENCE: the light is read at the block's feet; the original reads it (from memory of the vanilla class, not read) about 0.6 above them, so it can be one light level apart. TEST: cargo test (domain crate) 870 pass; clippy of the domain crate clean, of the hooks crate one warning, not mine (crane/draw_line.rs:121, useless f64::from). DEFERRED: see above. CORE-NEEDS: none.

## Resolution

### 2026-12-31T03:54:08Z · @conductor

A carried block is as dark as its place: its block_display has no brightness of its own any more
