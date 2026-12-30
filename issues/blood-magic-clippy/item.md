---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: blood-magic-3
---

# blood_magic: clippy redundant_closure in src/alchemy/recipe.rs:97 blocks -D warnings

cargo clippy --all-targets -- -D warnings fails on inputs[j].as_ref().and_then(|have| container(have)); owned by another lane, not altar work
