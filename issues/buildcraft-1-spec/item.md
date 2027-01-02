---
created: 2026-12-24
updated: 2026-12-24
type: task
status: done
priority: normal
epic: absurdly-gabby-corn
labels:
- mod:buildrust
- step:1
- story
closed: 2026-12-24
closed_by: claude
---

# buildrust: 1 Spec

## Description

## Comments

### 2026-12-24T21:43:55Z · @spec-writer

[spec-writer] done: Map mode done: buildrust spec rewritten from both Java builds, features.json with 24 blocks, 58 items, 15 features; 0 recipes counted as registry, 7 recipe groups documented; no GUIs in the Tekkit server build.
Files: planning/mods/buildrust.md, planning/mods/buildrust.features.json
REGISTRY: 24 blocks, 58 items, 0 recipes as entries (recipes in spec section 7), 0 GUIs. HOOKS: block entity tick, power consumer/producer, item menus, fluid tanks per face, item pipes per face, bucket pickup, fake-player break/place, world generation, network sync, chunk loading. CORE: wrench, shared with rustpower_2 (also frame, pipe, pump). Gears not shared in the check. Direwolf20 decompiled ok (397 files). Tekkit has no silicon package: lasers, assembly, chipsets, gates, wires, facades, emerald/void/sandstone pipes are Direwolf20 only. OPEN: 5 open questions listed in spec.

### 2026-12-24T21:50:08Z · @spec-writer

[spec-writer] partial: part05 (engines, factory machines, silicon): Java numbers and GUIs read and saved to the progress file; part05.md, part05.features.json and part05 tickets not written (token budget reached).
Files: target/fleet/progress/buildcraft-1-spec.md
Next agent: read the part05 section of target/fleet/progress/buildcraft-1-spec.md first (verified numbers, do not reread), then read the Not read yet list, then write planning/mods/buildrust.parts/part05.md, part05.features.json and tickets/part05.json, then run make fleet-tickets MOD=buildrust CHECK=1. HOOKS: block entity tick, power consumer, item menus, fluid tanks per face, item pipes, bucket pickup, world generation, chunk loading, network sync. CORE: wrench (shared). OPEN: the not-read list in the progress file; gate recipes belong to part06.

### 2026-12-24T21:53:30Z · @spec-writer

[spec-writer] partial: part06 (transport pipes) partly researched; no part06 spec, features or tickets files written; token budget reached at 46 turns
Files: target/fleet/progress/buildcraft-1-spec.md
Findings for item/liquid/power/gate/GUI/facade/shape are in target/fleet/progress/buildcraft-1-spec.md under part06 (read those, do not reread Java for them). Left: write planning/mods/buildrust.parts/part06.{md,features.json}, planning/mods/buildrust.tickets/part06.json; read PipeLiquidsWood/PipeTransportLiquids moveFromPipe (193-281), usePipeLoss default, EnergyPulser, BuildRustTransport 130-240 (item recipes/diamondTextures), pipeWireRender 240-325, TileGenericPipe methods. Power needs MJ from part05 (keys unknown). Gate id mismatch with the spec: one gate item with 7 metas, not iron/gold/diamond items.

### 2026-12-24T21:54:25Z · @spec-writer

[spec-writer] done: part05 (engines, tank/pump, well, hopper, auto workbench, frame, oil, refinery, quarry, laser, assembly tables): outline, features and 28 tickets written; check clean for part05 (71 coverage gaps left are other parts).
Files: planning/mods/buildrust.parts/part05.md, planning/mods/buildrust.parts/part05.features.json, planning/mods/buildrust.tickets/part05.json
TICKETS: 28 tickets, 2770k tokens, keys depended on in other parts: none. HOOKS: block entity tick, power consumer/producer, fluid tanks per face, item menus, bucket pickup, world generation, chunk loading. CORE: none used (wrench shared with rustpower_2 per part01). OPEN: 7 (listed in follow_ups).

### 2026-12-24T21:56:05Z · @spec-writer

[spec-writer] done: part06 (pipes, gates, wires, facades; with part07's six files): part06.md, part06.features.json (1 block, 42 items, 5 features) and part06.tickets/part06.json (28 tickets, about 3.6M tokens) written; make fleet-tickets CHECK=1 shows no part06 problem (23 remaining problems are other parts' ids).
Files: planning/mods/buildrust.parts/part06.md, planning/mods/buildrust.parts/part06.features.json, planning/mods/buildrust.tickets/part06.json
TICKETS: 28 tickets, keys part06-*; depends on no other part's keys. CORE: none used; MjReceiver from crates/rekkit_hooks/src/power.rs named in part06-power and part06-glue-power. HOOKS: block entity tick, power consumer/producer, item entities, fluid tanks per face, container slots, redstone input. OPEN: 9 items below. Gate ids: the port's ids split the Java's one ItemGate (7 metas); tier names from the language file. Pipe block `pipe` is the shape shared by all pipes; the content ticket part06-content-a covers it. Gate and facade GUIs are in part06-glue-gui and part06-art-filters/part06-art-gates.

### 2026-12-24T21:56:05Z · @conductor

Report filed, status not changed to done: For more information, try '--help'.. Redo this work when the issue is ready (make fleet-ready).

### 2026-12-24T21:58:53Z · @spec-writer

[spec-writer] partial: part03 (core and builders) outline, features and 18 tickets written; check clean; 20 java-show budget spent, several builder members unread (see follow_ups).
Files: planning/mods/buildrust.parts/part03.md, planning/mods/buildrust.parts/part03.features.json, planning/mods/buildrust.tickets/part03.json
TICKETS: 18 tickets, 1680k tokens (effort_k sum). Keys depended on in other parts: part05-engine-glue (glue tickets copy its file). HOOKS: block entity tick, power consumer (25 MJ per step, filler and builder), item menus (filler, builder, architect, library), world generation (eternal spring), wrench use. CORE: wrench (shared with rustpower_2); gears and chipsets are plain items. REGISTRY: 7 blocks, 13 items, 3 features in part03. OPEN: 8 (see follow_ups). Check: fleet-tickets MOD=buildrust CHECK=1 clean (74 tickets overall). Art tickets (asset-smith, step 5) not written: texture file names come from the contracts that the content tickets create.

## Resolution

### 2026-12-24T21:43:55Z · @conductor

Map mode done: buildrust spec rewritten from both Java builds, features.json with 24 blocks, 58 items, 15 features; 0 recipes counted as registry, 7 recipe groups documented; no GUIs in the Tekkit se

### 2026-12-24T21:54:25Z · @conductor

part05 (engines, tank/pump, well, hopper, auto workbench, frame, oil, refinery, quarry, laser, assembly tables): outline, features and 28 tickets written; check clean for part05 (71 coverage gaps left

## Reopen Notes — 2026-12-24

_Add rationale for reopening here._

## Reopen Notes — 2026-12-24

_Add rationale for reopening here._
