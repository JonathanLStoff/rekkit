---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: icbm-3-code
---

# contract: Frost Bite water rule conflicts with the Java af() reading

The contract attribute says Frost Bite extinguishes and removes itself in water, but the spec and PDongShang.java:18 use af() as isBurning. Entity#af is not in the RustBM decompile, so it could not be checked here. The owner of the contract must say which one holds; the port currently follows burning.
