---
created: 2026-12-29
updated: 2026-12-29
type: feature
status: open
priority: normal
epic: ccsensors-3-code
---

# rekkit_hooks: a `readings` capability so sensor cards stop reading other ports' private saved names

crates/rekkit_hooks/src/readings.rs: `#[mod_api::extension] pub trait Readings: Send + Sync { fn values(&self, host: &mut dyn ServerHost) -> Vec<(String, peripheral::Value)>; }` and `pub const READINGS: CapabilityKey<dyn Readings> = CapabilityKey::extension("rekkit:readings");`, asked with no side. Implemented by buildrust, inrustrialcraft_2, rustpower_2, equivalent_rust_2 with the keys of ccrustsensors spec 2.6. A rename in a port now silently empties a reading.
