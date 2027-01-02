---
created: 2026-12-25
updated: 2026-12-25
type: feature
status: open
priority: normal
epic: rekkit-core-3
labels:
- core
- compat
- for:equivalent_rust_2
---

# EE2 auto-populating cross-mod recipe-graph EMC solver (post-all-mods)

Build a ProjectE-style recipe-graph EMC propagation solver in crates/rekkit_core (consumed by equivalent_rust_2) to auto-populate and trickle down EMC values across all completed mods: (1) Minimal base seed table of raw non-craftable world resources using rekkit_core::materials::classify so c: tags seed all mods at once; (2) Fixed-point min-cost propagation over ALL loaded mods vanilla + custom machine recipes (Alloy Furnace, Macerator, Compressor, Extractor, Rolling Machine, Pulverizer, Induction Smelter, Xeno's Reliquary Tome of Alkahestry); (3) USER POLICY MAX-YIELD DIVISOR RULE (planning/classic-bug-policy.md): every sub-item obtainable by breaking down a parent item MUST be capped/derived by dividing by the HIGHEST yield across all loaded recipes — EMC(sub_item) <= floor(sum(EMC(inputs)) / max_yield) (e.g., if Blaze Rod = 20 and IC2 Macerator gives 5 Blaze Powder, Blaze Powder = 4). Post-solve invariant: assert output_emc * count <= sum(input_emc) for every recipe; (4) Build-time generator scripts/gen_emc_table.py emitting planning/emc-values.json + missing-EMC audit list, plus runtime recipe-merge hook in EE2; (5) Final audit pass after all mods finish.
