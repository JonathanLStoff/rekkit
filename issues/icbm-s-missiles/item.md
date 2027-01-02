---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: achingly-humdrum-wall
labels:
- mod:icbm
- step:1
closed: 2026-12-28
closed_by: conductor
---

# rustbm spec slice: missiles

Part mode on the slice missiles: files in target/fleet/parts/icbm_slices/missiles.txt, brief in target/fleet/prompts/icbm-slice.md

## Comments

### 2026-12-28T08:10:58Z · @spec-writer

[spec-writer] done: Missiles slice written: entity EDaoDan flight, launch, impact, protection, chunks, NBT; 29 items; 28 tickets (22 contract, 6 build).
Files: planning/mods/icbm.parts/missiles.md, planning/mods/icbm.parts/missiles.features.json, planning/mods/icbm.tickets/missiles.json
COUNTS: blocks 0, items 29 (22 kind missiles, module, 4 specials, rocket_launcher, defuser), entities 1 (missile), features 4, multiblocks 0; tickets 28 (22 test-smith contract tickets in 11 groups of up to 3 ids, 6 build tickets), 1630k effort. DEPENDS ON other slices: carriers-registry (ZhaPin kinds, tiers, names, explosive.rs), blasts keys for ZhaPin.createBaoZha (not named; blasts_basic-explosive-core is the likely one), launcher slice keys for TFaSheDi/TXiaoFaSheQi claims (not yet ticketed), radar slice for RadarRegistry (not ticketed), tracker ItGenZongQi (item not in this slice's list, owner unnamed). fleet-tickets CHECK=1 leaves one problem outside my lines: entity turret_seat has no covering ticket (sentry slice). UNREAD/OPEN: ZhaPin.createBaoZha and kind blast effects; TFaSheDi/TXiaoFaSheQi launch code; RadarRegistry; ItGenZongQi; RustBMFlags and ModFlags registry; IC2 electric item base; MShouFaSheQi and RDaoDan model geometry; isCruise() callers; config Max Missile Distance (DAO_DAN_ZUI_YUAN) used outside ZhuYao. Quirks kept (not fixed): kind 0 and cluster children use plain 5.0 blast; nuclear cluster draws cluster model; cluster/nuclear parents vanish silently after last child; baoZhaGaoDu is target Y used as fuse depth; save/reload loses motion; item config clash ItemID12/ItemID15 both 3911; defuser charges missiles but does nothing. Make fleet-inbox not run by request of the slice brief.

## Resolution

### 2026-12-28T08:10:58Z · @conductor

Missiles slice written: entity EDaoDan flight, launch, impact, protection, chunks, NBT; 29 items; 28 tickets (22 contract, 6 build).
