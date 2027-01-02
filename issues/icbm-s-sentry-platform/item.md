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

# rustbm spec slice: sentry_platform

Part mode on the slice sentry_platform: files in target/fleet/parts/icbm_slices/sentry_platform.txt, brief in target/fleet/prompts/icbm-slice.md

## Comments

### 2026-12-28T08:15:18Z · @spec-writer

[spec-writer] done: sentry_platform slice written: turret platform block, tile state and slots, container shift rules, three screens, terminal commands, access levels; 6 tickets; ticket check clean for own lines (one unrelated error on entity turret_seat).
Files: planning/mods/icbm.parts/sentry_platform.md, planning/mods/icbm.parts/sentry_platform.features.json, planning/mods/icbm.tickets/sentry_platform.json
Counts: blocks 1 (turret_platform), items 0, features 2 (platform_terminal, platform_access), entities 0, multiblocks 0, tickets 6 (2 test-smith contract tickets: sentry_platform-contract-turret_platform and sentry_platform-contract-b-turret_platform; 4 builders: sentry_platform-access-users, sentry_platform-terminal-commands, sentry_platform-block-tile, sentry_platform-screens). Depends on other slices: sentry_turrets for the turret request (J), voltage and the turret's getName/getRequest used by the platform; the turret block item (RustBMSentry.blockTurret) for placement; RustBMSentry.conventionalBullet and ItemAmmo for the ammunition slot rules (ammo slice). Not in this slice: turret, ammo items, the base classes BlockMachine, TileEntityIC2Runnable and the UE electricity base (their voltage and IC2 numbers are marked, not read). Unread: TileEntityBaseTurret (turret slice), ISpecialAccess/ITerminal interface bodies (signatures only from the outline), the base-class breakBlock drop rule for stored items (open: whether items drop on destroy). Ticket check: make fleet-tickets MOD=rustbm CHECK=1 passes for my lines; it reports 'no ticket covers entitie turret_seat', which is another slice's entity. make fleet-inbox was not run (the slice brief forbids it for spec-writers). Open questions: (1) sentry_platform-block-tile should be after the sentry_turrets turret ticket that gives the turret request; key unknown here. (2) getUpgrades loops 12<4 and never counts upgrades: kept as a named quirk, conductor to decide fix or keep. (3) the Protection tab opens the ammunition screen: kept. (4) RustBMSentry.conventionalBullet mapped to the bullet item id: confirm with the ammo slice. (5) GuiContainer xSize default (176) assumed, not set in the Java.

## Resolution

### 2026-12-28T08:15:18Z · @conductor

sentry_platform slice written: turret platform block, tile state and slots, container shift rules, three screens, terminal commands, access levels; 6 tickets; ticket check clean for own lines (one unr
