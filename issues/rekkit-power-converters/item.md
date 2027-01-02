---
created: 2026-12-25
updated: 2026-12-25
type: feature
status: open
priority: normal
epic: rekkit-core-3
labels: [core, power]
---

# rekkit_core + rekkit_hooks: universal power converters for all energy types (EU, RF, MJ, Blutricity, AE)

Add shared universal power converter logic in crates/rekkit_core (using EnergyUnit and convert_energy across EU, RF, MJ, BlutricityWatt, Steam, and AE) and cross-mod bridge blocks/capabilities in crates/rekkit_hooks (bridging eu::EU, rf::RF, power::MJ, Blutricity, Steam, and AE while keeping EU and RF strictly separate). USER POLICY (planning/classic-bug-policy.md): enforce strict energy conservation (round down, zero infinite-energy rounding loops), apply a 5-10% conversion tax, and fix high-tier EU packet vaporization / transformer bypass bugs.
