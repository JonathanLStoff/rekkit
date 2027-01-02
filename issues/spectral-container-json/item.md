---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: blood-magic-2
---

# spectral_container.json (contract_b): placement scenario contradicts the Java

It expects a bare setblock container to be there after 2 ticks; TESpectralContainer:32-76 removes one with no ticksRemaining on its first tick.
