---
created: 2026-12-30
updated: 2026-12-30
type: bug
status: open
priority: normal
epic: charging-bench-3-2
---

# rekkit_hooks: eu::give should offer the rest of a packet to the next sides

It returns after the first sink that wants energy even when that sink took only part, so two receivers cannot share one packet in a single call. Wanted: same signature, keep rest = packet, for each willing sink rest = inject(rest), stop at rest 0, return packet - rest. Callers can loop side by side meanwhile.
