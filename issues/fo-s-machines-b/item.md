---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: downright-abject-wax
labels:
- mod:forestry
- step:1
---

# forustry spec slice: machines_b

## Description

Part mode on the slice machines_b: files in target/fleet/parts/forestry_slices/machines_b.txt, brief in target/fleet/prompts/forestry-slice.md

## Comments

### 2026-12-28T07:18:51Z · @spec-writer

[spec-writer] partial: Machines_b spec written for the fermenter, moistener, squeezer, still, rain tank and rainmaker; 12 tickets (1210k) and JSON validated. Some helper formulas and base-class internals were not read.
Files: planning/mods/forestry.parts/machines_b.md, planning/mods/forestry.parts/machines_b.features.json, planning/mods/forestry.tickets/machines_b.json
Blocks 6 (fermenter, moistener, squeezer, still, raintank, rainmaker), items 0, features 0, entities 0, multiblocks 0, tickets 12 (4 test-smith contract tickets covering 2 contract and 2 contract_b groups, 1 content-author, 5 domain-builder, 2 hook-engineer). Depends on other slices: engines-powered-base (after of fermenter, squeezer, still and their tickets; the three RF machines). Not read (turn cap): TilePowered base (getProgressScaled, getWorkCounter), TileFermenter 195-201 scaled getters, TileRaintank 127-129, TileMoistener 367-373 scaled getters, TileStill and TileSqueezer constructors, TileMillRainmaker getGui/getContainer, TankManager side rules, InventoryUtil.tryAddStack arguments, ContainerLiquidTanks bases, GuiForustryTitled size. make fleet-tickets CHECK=1 not run (brief forbids it without SCHEMA=1). Open questions: moistener product slot range, rainmaker slot 0 extraction, tank side rules, raintank energy hint. Process note: make fleet-inbox was run once, against the brief, and it moved an earlier copy of this file to target/fleet/inbox/bad/fo-s-machines_b.json; this copy was rewritten to the inbox path.
