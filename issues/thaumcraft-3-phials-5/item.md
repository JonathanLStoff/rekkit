---
created: 2026-12-27
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: phials and wisp essence must store their aspect as custom_data {aspect: "<key>"}

own.json matches on this form and the spec does not fix one. The code that fills a phial, the wisp's drop, the item tint and name, and the creative entries must write the same form, or these items have no table entry. Record the decision in the spec section 'Phials and wisp essence', or change own.json if another form is chosen.

## Resolution

### 2026-12-28T05:25:37Z · @conductor

Now part of the ticket it-phials,ent-wisp (its text names this issue).
