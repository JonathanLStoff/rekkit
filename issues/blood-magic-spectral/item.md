---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:sigils-spectral
- mod:blood_magic
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@blood-magic-shared', '@blood-magic-contracts-11', '@blood-magic-contracts-12']
---

# blood_magic: Spectral block, spectral container and mimic block

Spectral block: a timed air-like block that counts down per tick and turns to air; right-click with an ItemBlock replaces it with that block and uses one item (not in creative). Spectral container holds one item and returns the contained block on expiry. Mimic block shows the contained block and returns exactly the block it holds when its timer ends. No duplication: the held block comes back once and the container is cleared in the same step. Done: make contract-check clean for the three; their level 1, 3 and 5 scenarios pass.

Size: ~160k tokens.
Covers: spectral_block, spectral_container, mimic_block
Read first: spec Gap fill: mimic and spectral blocks, Design: rules that hold everywhere
Java: SpectralBlock, BlockSpectralContainer, TESpectralBlock, TESpectralContainer, MimicBlock, TEMimicBlock
Files: mods/blood_magic/src/sigil/spectral.rs, mods/blood_magic/src/sigil/mimic.rs, mods/blood_magic/hooks/src/glue/spectral.rs, mods/blood_magic/hooks/src/glue/mimic.rs
