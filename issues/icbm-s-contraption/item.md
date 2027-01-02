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

# rustbm spec slice: contraption

Part mode on the slice contraption: files in target/fleet/parts/icbm_slices/contraption.txt, brief in target/fleet/prompts/icbm-slice.md

## Comments

### 2026-12-28T08:00:30Z · @spec-writer

[spec-writer] done: Contraption slice spec written: 7 blocks, 1 item, 1 feature, 13 tickets (about 1020k tokens); ticket check clean for contraption lines.
Files: planning/mods/icbm.parts/contraption.md, planning/mods/icbm.parts/contraption.features.json, planning/mods/icbm.tickets/contraption.json, planning/mods/icbm.md, planning/mods/icbm.features.json
Counts: blocks 7 (glass_pressure_plate, glass_button, spikes, poison_spikes, flammable_spikes, proximity_detector, camouflage), items 1 (signal_disrupter; the spike item form IBZha is shared by the three spike ids), features 1 (frequency_key), entities 0, multiblocks 0, tickets 13 (6 contract/contract_b test-smith, 2 content-author, 5 build), about 1020k tokens. Keys of other slices depended on: none directly; shared file planning-side src/frequency.rs may be used by other RustBM slices and must be ordered. Not read: base classes alo, ajf (glass plate and button press logic), RustBMBlock, BlockMachine, TIC2Runnable (wattsReceived, prevWatts, isDisabled, getVoltage), ItIC2ElectricItem, IEMPBlock, GuiBase (xSize, ySize), ZhuYaoWanYi registrations, packet handlers RustBM|E and RustBM|C, render RBYinXing (824 lines, camouflage look), and RustBMRenderBlocks' user (falling block entity, not in this slice). Vanilla identities unsure: amq.P, amq.ad, amq.ac, amq.Y, amq.x, lh.g, ll.u.H, agi.r/y/n. Ran make fleet-tickets MOD=rustbm CHECK=1 as the brief asks; it merged the parts into planning/mods/icbm.md and rustbm.features.json. The check also flagged blasts_basic-fragment after an unknown key (another slice, not mine). Layout: spikes and glass logic have no decided file, so they use src/contraption.rs (new), flagged for the conductor.

### 2026-12-28T08:07:36Z · @spec-writer

[spec-writer] done: Contraption slice corrected with the 1.4.7 MCP names: glass button is BlockButton (sensible, so arrows press it), glass plate is BlockPressurePlate (everything sensitivity), spikes have no collision and a half-high outline, camouflage isYing controls collision; ticket check clean for contraption lines.
Files: planning/mods/icbm.parts/contraption.md, planning/mods/icbm.parts/contraption.features.json, planning/mods/icbm.tickets/contraption.json, planning/mods/icbm.md, planning/mods/icbm.features.json
Counts: blocks 7 (glass_pressure_plate, glass_button, spikes, poison_spikes, flammable_spikes, proximity_detector, camouflage), items 1 (signal_disrupter), features 1 (frequency_key), entities 0, multiblocks 0, tickets 13 (6 contract/contract_b test-smith, 2 content-author, 5 build), about 1020k tokens. Correction pass: all vanilla names resolved from target/fleet/mcp/147/names.tsv (alo, ajf, agi.r/y/n, amq.P/x/ad/ac/Y/j/k, lh.g, ll.u, lq.c setFire, md, vq, up, ur). Box names corrected: Block.e is collision and b_ is selection; spikes have no collision and a half-high outline; camouflage isYing gates collision (outline always). Plate sensitivity EnumMobType.everything; button sensible = true (arrows press it), press time is the inherited BlockButton tickRate, value not read. Still not read (mod's own base classes, not vanilla): RustBMBlock, BlockMachine, TIC2Runnable (wattsReceived, prevWatts, isDisabled, getVoltage), ItIC2ElectricItem, IEMPBlock, GuiBase (xSize, ySize), ZhuYaoWanYi registrations, packet handlers RustBM|E and RustBM|C, RBYinXing renderer, and the falling-block entity that uses RustBMRenderBlocks. Dependencies on other slices: none directly; the file src/frequency.rs may be shared with other RustBM slices and must be ordered. The ticket check also reports entity coverage problems (missile, turret_seat) and blasts_basic-fragment ordering, all from other parts, none from contraption. Layout: glass and spike logic use src/contraption.rs (new, not in the decided layout). Ran make fleet-tickets MOD=rustbm CHECK=1 as the brief asks, which merged the parts into planning/mods/icbm.md and rustbm.features.json.

### 2026-12-28T08:07:36Z · @conductor

Report filed, status not changed to done: issuectl close icbm-s-contraption: Error: validation: issue icbm-s-contraption already has a closing status (done); use `update` to change status. Redo this work when the issue is ready (make fleet-ready).

## Resolution

### 2026-12-28T08:00:31Z · @conductor

Contraption slice spec written: 7 blocks, 1 item, 1 feature, 13 tickets (about 1020k tokens); ticket check clean for contraption lines.
