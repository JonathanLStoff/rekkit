---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: mystcraft-2-scaffold
labels:
- key:blocks-contract-b-g2
- mod:mystcraft
- role:test-smith
- step:2
- ticket
- needs-split
---

# mystcraft: Contracts B: book receptacle, crystal, link portal, star fissure (independent check)

Write contract files for these four blocks independently from the Java and the spec, in the same fields as the other contract ticket. GUI: 8 tile slots, 4 notebook tabs and 4 page slots at the same positions, plus the ink tank gauge (16 x 70 px, filled to ink/1000). Do not read the other contract. Done: make contract-check is clean for these four blocks.

Size: ~60k tokens.
Covers: receptacle, crystal, linkportal, starfissure
Read first: spec Machines / devices, Hooks needed
Java: BlockBookReceptacle#b_, BlockCrystal#a, BlockLinkPortal#a, BlockStarFissure#a
Files: planning/mods/mystcraft.contract_b/receptacle.json, planning/mods/mystcraft.contract_b/crystal.json, planning/mods/mystcraft.contract_b/linkportal.json, planning/mods/mystcraft.contract_b/starfissure.json

## Comments

### 2026-12-31T10:46:44Z · @test-smith

[test-smith] partial: Wrote B contracts for receptacle, crystal, linkportal, starfissure. Not run through make contract-check.
Files: planning/mods/mystcraft.contract_b/receptacle.json, planning/mods/mystcraft.contract_b/crystal.json, planning/mods/mystcraft.contract_b/linkportal.json, planning/mods/mystcraft.contract_b/starfissure.json
Linkportal: no scenario for walk-through teleport or colour from the linked book; those attributes are open. Starfissure: no scenario for the teleport with sound and yaw; open. Starfissure hardness is not set in Java (constructor a(0.4F) unclear). Starfissure shape written as zero box (outline said none). Receptacle attached-face sprite (asset index 1) has no key in the format. Unbreakable and drop-nothing scenarios are weak (setblock destroy may bypass hardness). Step forms assumed as for b-2.

### 2026-12-31T10:46:44Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.
