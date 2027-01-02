---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: the thaumium tools have no crafting recipes

src/research/book.rs:304 names thaumrust_3:crafting/thaumium_pickaxe, but no recipe file for the thaumium pickaxe exists in content/data; the pickaxe and sword were searched for, so check all five. The ticket does not list recipes, though the contract notes expect unit tests of them. Skip if a recipe ticket already covers it.

## Resolution

### 2026-12-28T16:02:42Z · @conductor

Now part of tc3-content-loose-4.
