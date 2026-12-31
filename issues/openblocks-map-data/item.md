---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:maps-map-data
- mod:openblocks
- role:domain-builder-pro
- step:3
- ticket
- needs-split
blocked_by: ['@openblocks-map-record', '@openblocks-map-reading', '@openblocks-scaffold-openblocks']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Map data: manager, save as custom data, network events, the 11-tick update

getMapData (negative id INVALID, no record EMPTY, else the record; the shared constants are never written: a write creates the record), createNewMap (a new id from the world's counter, a record with that scale, dirty and saved), markDataUpdated (dirty and into the server's set; the projector's mark only with a world and an id of 0 or more). Save per map id through level_set_map_custom_data and level_map_custom_data (server file, client copy). The packets: request (client to server, ids), response (to the requester only, compressed, valid records, a map larger than one payload in pieces), updates (all dirty ids to every player every 11 ticks through server_tick, then the set is cleared). The client asks for the ids of an update and keeps a stub after a request. Done: the unit tests of the manager's rules pass, the hook adapter builds, and a world round trip keeps a map after reload.

Size: ~150k tokens.
Covers: map_data
Read first: spec The manager (`MapDataManager`, server and client), The map record (`HeightMapData`, the world's saved data)
Java: MapDataManager#getMapData, MapDataManager#createNewMap, MapDataManager#markDataUpdated, MapDataManager#requestMapData, MapDataResponseEvent, ServerTickHandler
Files: mods/openblocks/src/maps/data.rs, mods/openblocks/hooks/src/maps/data.rs

## Comments

### 2026-12-30T20:08:37Z · @domain-builder-pro

[domain-builder-pro] partial: Store, files and messages written; unit tests pass, not yet proven in the game. Temporary TRIAL logging is still in the code
Files: mods/openblocks/src/maps/data.rs, mods/openblocks/hooks/src/maps/data.rs, mods/openblocks/hooks/src/lib.rs
Store, files and messages written; unit tests pass, not yet proven in the game. Temporary TRIAL logging is still in the code. INTERIM report, written while the first trial run (mapa) is still playing: nothing has been seen to pass in the game yet. It will be replaced.

### 2026-12-30T21:28:50Z · @domain-builder-pro

[domain-builder-pro] partial: The store of the maps: files, marks for what changed, messages, the client's copies.
Files: mods/openblocks/src/maps/data.rs, mods/openblocks/hooks/src/maps/data.rs, mods/openblocks/hooks/src/lib.rs
STATUS: partial (the token budget ended the work). LEFT: play again on build 3 or later: the drawn map after a relog, once the mapping job draws (passed in mapc on build 2; build 3 has no drawing). Proven: a drawn map is the same on server and client and after closing and opening the world (mapc, build 2, by checksum); its number, middle and scale after the relog on build 3 (mg1a, mapc on BUILD 2 only: that map is blank there, as nothing draws yet); changes reach the client while drawing (mapb, mapc: every new checksum of the server was followed by the same one on the client); maps drawn in one world kept their own numbers and contents (mapb: 1, 2, 3); numbers 5000000, -3 and 500 without a record do no harm (mi2a). A relog in these runs closes and opens a single-player world, which stops and starts its server; a dedicated server was NOT tried. DIFFERENT: at most 128000 numbers, larger or negative ones are refused by the cartographer; a missing record is made instead of writing into the shared empty one. FOR THE NEXT AGENT: data::edit marks a change, data::copy / copy_or_ask read the client's copy.

### 2026-12-30T21:28:51Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-30T21:59:28Z · @conductor

Commit 7c26c0e0d. Files of 64 maps, index, unreadable file never overwritten, number never given twice: read and unit-tested; ids kept over a relog played in il1.
