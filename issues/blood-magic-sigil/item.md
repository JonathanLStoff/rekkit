---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:sigils-holding
- mod:blood_magic
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@blood-magic-suppression', '@blood-magic-shared', '@blood-magic-contracts-11', '@blood-magic-contracts-12']
---

# blood_magic: Sigil of holding (inventory and GUI) and divination sigil

Sigil of holding (EnergyItems, no LP in the config table): a 2-screen virtual inventory stored in the item's data, the holding GUI (ContainerHolding, GuiHolding, InventoryHolding, slot rules from SlotHolding), scroll through HoldingPacketProcessor. Divination sigil (reagent manipulator, bindable, ISigil) reads the reagent tank. Done: make contract-check clean for both; the GUI scenario at level 4 (photo) passes and the slot count matches the original.

Size: ~190k tokens.
Covers: sigil_of_holding, divination_sigil
Read first: spec blood_magic: item registry (slice: items), Gap fill: config defaults (BloodMagicConfiguration#syncConfig, lines 50-298)
Java: SigilOfHolding, ContainerHolding, GuiHolding, InventoryHolding, SigilDivination
Files: mods/blood_magic/src/sigil/holding.rs, mods/blood_magic/src/sigil/divination.rs, mods/blood_magic/hooks/src/glue/sigil.rs
