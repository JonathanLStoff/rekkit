---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: thaumcraft-3
---

# horizon: write a villager's offers while the host's own trade window is open

native_merchant_refs.rs merchant_write refuses when the trade is open in the host's window, though it works for a guest's. A wizard's new offer therefore appears only after the host closes the window.
