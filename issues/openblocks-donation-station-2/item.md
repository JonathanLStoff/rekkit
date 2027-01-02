---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:decor-donation_station
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-donation-station', '@openblocks-flag-donation', '@openblocks-flag-donation-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: donation_station: block entity, piggy drawing, chest loot entry

Build src/decor/donation_station.rs and hooks/src/decor/donation_station.rs: the block entity with one input slot (its item kept in NBT, saved and loaded), openable from any click (default_block_use, server), no tick; the drawing: block_entity_submit draws the standing piggy as its ten boxes (ModelPiggy, texture textures/models/piggy.png, 1/16 block per pixel, pivots and tilts as the outline lists), translated to the block's top centre, turned 180 degrees around x and by minus the facing around y. The loot setting loot/donationStation (default off) adds one chest entry of this station, weight 2, min 1, max 1, through loot_table_load when on. The screen is donation_station-screen. Every hook checks its openblocks: namespace first. Done: the L3 and L4 scenarios for the slot and the piggy pass, the loot entry is present only when the setting is on, and make contract-check is clean for donation_station.

Size: ~150k tokens.
Covers: donation_station, donation_urls
Read first: spec donation_station
Java: BlockDonationStation, TileEntityDonationStation, ModelPiggy, TileEntityDonationStationRenderer
Files: mods/openblocks/src/decor/donation_station.rs, mods/openblocks/hooks/src/decor/donation_station.rs

## Comments

### 2026-12-30T09:16:19Z · @domain-builder-pro

[domain-builder-pro] done: Donation station in the world: facing, its slot, the piggy, the optional loot.
Files: mods/openblocks/src/decor/donation_station.rs, mods/openblocks/hooks/src/decor/donation_station.rs, mods/openblocks/hooks/src/decor/mod.rs, mods/openblocks/hooks/src/lib.rs
TEST: cargo test (232 passed), cargo clippy, hooks test (19 passed) and clippy, check-mods: all pass at the end. IN GAME: placement and 'keeps its porkchops and its facing' passed in decg4, the piggy's photo in decg3; the piggy in all four directions looked at in decs8 (eyes, snout, ears, tail, coin slot as in the texture). Slot 300 and the reload: corrected steps passed in decs6 (follow-up). Loot on and off: decs7, dungeon chest; the mineshaft chest only by unit test. The engine gives a new block entity its slot with its first written tick, so the station ticks once for real. CORE-NEEDS: none.

## Resolution

### 2026-12-30T09:16:19Z · @conductor

Donation station in the world: facing, its slot, the piggy, the optional loot.
