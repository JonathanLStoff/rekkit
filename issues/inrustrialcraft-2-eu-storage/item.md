---
created: 2026-12-30
updated: 2026-12-30
type: feature
status: open
priority: normal
---

# inrustrialcraft_2: storage blocks answer the shared EuStorage capability (EMP drain)

## Description

## Comments

### 2026-12-30T13:07:17Z · @lead

Shared interface landed 12-30 08:06 in crates/rekkit_hooks/src/eu.rs: trait EuStorage { stored, capacity, set_stored }, key EU_STORAGE = inrustrialcraft_2:eu_storage, lookup eu::storage(game, pos) (no side). Why: the original ICBM EMP wave (rustbm spec, 'blasts_waves: EMP blast') sets every IC2 IEnergyStorage block entity in its radius to 0 stored; the port drained only rustbm: blocks. Owed here: the BatBox, MFE, MFSU (and any other block whose original implements IEnergyStorage) register a provider for EU_STORAGE in their capability hook; one scenario: an EMP beside a charged MFSU leaves it at 0. Consumer: rustbm (slice icbm-p27) calls eu::storage(pos).set_stored(0) in the wave. IC2's own electric ITEMS are not drained by the original (only ICustomElectricItem addons), so no item interface was added. Not this lane's mod: inrustrialcraft_2 is in swarm-needs-live.
