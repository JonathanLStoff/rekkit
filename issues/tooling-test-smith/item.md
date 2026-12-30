---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: soul-shards-2-2
---

# tooling: test-smith brief asks for checks that cannot pass on a contract ticket before the crate exists

For soul-shards-contracts-11 the brief lists cargo test, e2e-gen and the e2e-mod dry run. Without mods/<id>, cargo test and the dry run fail, and e2e-gen creates a mods/<id> folder holding only tests/e2e_actions.json.
