---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: mystcraft-1-spec
labels:
- key:other_a-contracts-client-fx-b
- mod:mystcraft
- role:test-smith
- step:1
- ticket
- needs-split
---

# mystcraft: Contracts B: Client effects: link panel, link particle, textures, sound loader

Write the second, independent contract of each pair for the same features, from the part spec alone and without copying the -a ticket. Behaviours: link_panel_disarm (Link panel overlay: branching lightning across the panel): L3: when a link panel opens, draws a re-randomised lightning network across it; link_particle (Link particle: short-lived spark on link activation): L3: spawns the link particle by name with a random scale; texture_liquid_fx (Animated Mystcraft liquid texture): L3: the liquid sheet animates each tick with a colour blend; texture_portal_fx (Animated link portal texture): L3: the portal sheet animates each tick from a byte table; sound_loader (Sound loader: copies mod sounds to the resource folder): L3: on sound load, copies missing sound files from the mod and registers them | L4: a failed file logs a warning and the rest still load. Done: each file exists and make contract-check passes for it.

Size: ~60k tokens.
Covers: link_panel_disarm, link_particle, texture_liquid_fx, texture_portal_fx, sound_loader
Read first: spec Client
Files: planning/mods/mystcraft.contract_b/link_panel_disarm.json, planning/mods/mystcraft.contract_b/link_particle.json, planning/mods/mystcraft.contract_b/texture_liquid_fx.json, planning/mods/mystcraft.contract_b/texture_portal_fx.json, planning/mods/mystcraft.contract_b/sound_loader.json

## Comments

### 2026-12-31T20:41:09Z · @test-smith

[test-smith] partial: No files edited. Every scenarios list stays empty. Files with a stated reason (not_observable/no_scenario) were kept as written. Not verified against the spec. contract-check MOD=mystcraft: 0 problems. Open: vial.json, liquid.json, linkbook_entity.json and network_packets.json (contract_b) state no reason for empty scenarios; scenario steps not written because the step vocabulary was not read in this slice.

### 2026-12-31T20:41:09Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.
