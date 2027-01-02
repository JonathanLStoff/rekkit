---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: blood-magic-3
---

# Sigil of holding: water, lava and void sigils inside it do nothing on a block

sigil_holding.rs use_on calls the inner part's use_on, but sigil.rs answers those three only in on_item_use_first; Holding needs on_item_use_first too (the Java's SigilOfHolding uses onItemUseFirst). Found by reading, not played.
