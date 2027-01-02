---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: icbm-3-code
labels:
- key:registry-ic2-energy-bridge
- mod:icbm
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@icbm-registry-rustbm']
---

# rustbm: Registry: IC2 energy bridge and electric item charge rules

Bridge the EU side through rekkit_hooks::eu with the Java's IC2 ratio (not found in these classes: UniversalElectricity.IC2_RATIO, TO_IC2_RATIO must be taken from the UE source), keeping the Java's rejects quirks. Done: energy scenarios pass at level 6.

Size: ~150k tokens.
Covers: ic2_energy_bridge, tracker, radar_gun, remote_detonator
Read first: spec Registry: IC2 energy bridge
Java: TIC2Runnable#injectEnergy, TIC2Storable#injectEnergy, ItIC2ElectricItem#charge, ItIC2ElectricItem#discharge
Files: mods/icbm/hooks/src/glue/registry.rs
