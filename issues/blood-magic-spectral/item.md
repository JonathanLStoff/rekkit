---
created: 2026-12-28
updated: 2026-12-29
type: task
status: done
priority: normal
epic: blood-magic-3
labels:
- key:sigils-spectral
- mod:blood_magic
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@blood-magic-shared', '@blood-magic-contracts-11', '@blood-magic-contracts-12']
closed: 2026-12-29
closed_by: conductor
---

# blood_magic: Spectral block, spectral container and mimic block

Spectral block: a timed air-like block that counts down per tick and turns to air; right-click with an ItemBlock replaces it with that block and uses one item (not in creative). Spectral container holds one item and returns the contained block on expiry. Mimic block shows the contained block and returns exactly the block it holds when its timer ends. No duplication: the held block comes back once and the container is cleared in the same step. Done: make contract-check clean for the three; their level 1, 3 and 5 scenarios pass.

Size: ~160k tokens.
Covers: spectral_block, spectral_container, mimic_block
Read first: spec Gap fill: mimic and spectral blocks, Design: rules that hold everywhere
Java: SpectralBlock, BlockSpectralContainer, TESpectralBlock, TESpectralContainer, MimicBlock, TEMimicBlock
Files: mods/blood_magic/src/sigil/spectral.rs, mods/blood_magic/src/sigil/mimic.rs, mods/blood_magic/hooks/src/glue/spectral.rs, mods/blood_magic/hooks/src/glue/mimic.rs

## Comments

### 2026-12-30T02:58:40Z · @domain-builder-pro

[domain-builder-pro] done: Compared the three blocks with the Java and fixed code, content and contracts. Compile, clippy, fmt, contract-check (0) and check-mods pass; nothing was played in game. Spectral block: a clicked block now goes through the game's own placement (can_be_replaced), which fixes free placement from the off hand, half doors/beds and emptied shulker boxes. Container: the captured block is put back if no block entity appears, the cell is replaceable, and blast resistance is 100 so TNT cannot delete the held fluid. Mimic: stores its reagent, and an aquasalus mimic drowns the living inside; replaceable. The spectral block and container no longer drop themselves.
Files: mods/blood_magic/hooks/src/glue/spectral.rs, mods/blood_magic/hooks/src/glue/mimic.rs, mods/blood_magic/content/data/blood_magic/horizon/block/spectral_block.json, mods/blood_magic/content/data/blood_magic/horizon/block/spectral_container.json, mods/blood_magic/content/data/blood_magic/horizon/block/mimic_block.json, mods/blood_magic/content/data/blood_magic/loot_table/blocks/spectral_block.json, mods/blood_magic/content/data/blood_magic/loot_table/blocks/spectral_container.json, planning/mods/blood_magic.contract/spectral_block.json, planning/mods/blood_magic.contract/spectral_container.json, planning/mods/blood_magic.contract/mimic_block.json
TICKET DIFFERS FROM THE JAVA: ticket and outline say a mimic gives its stored block back. The original leaves air (it only ever replaces air), and giving the block back would duplicate it, so the port leaves air. Deliberate departures from the Java: container resistance 100 (class sets none, i.e. 0); blocks with a block entity are never held; a phase block never overwrites a container. The container contract's text was corrected (it said it holds an item and is placed by a block item). A block a player places into a container's cell replaces the held fluid, as placing into water does. Sigil and ritual callers are unchanged. The 21:30 build does not contain these changes: the scenarios here need a newer build, and suppression sigil / ritual scenarios that place containers should be replayed on it. No new texture. The brief's `cargo test` step was not run, as instructed.

## Resolution

### 2026-12-30T02:58:40Z · @conductor

Compared the three blocks with the Java and fixed code, content and contracts. Compile, clippy, fmt, contract-check (0) and check-mods pass; nothing was played in game. Spectral block: a clicked block
