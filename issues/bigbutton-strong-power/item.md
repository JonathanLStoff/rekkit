---
created: 2026-12-29
updated: 2026-12-29
type: feature
status: done
priority: normal
epic: openblocks-2-scaffold
closed: 2026-12-29
closed_by: conductor
---

# bigbutton: strong power on the wall side needs a test the vanilla redstone cannot give

The Java's func_149748_c returns 15 only toward the wall. Without a block that reads strong power alone, the contract cannot prove the strong half; a person or a Rust-side probe (isProvidingStrongPower read through horizon-ctl) would be needed.

## Resolution

### 2026-12-30T00:42:39Z · @conductor

A lamp behind the wall block shows strong power, one beside the wall block does not get weak power through it. The settle round uses this.
