---
created: 2026-12-27
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: tooling-test-writers
---

# Shell guard hook appears to refuse commands that only mention the word tree in text

A Bash command writing worldgen files was refused as 'Refused (tree)' though it never ran the tree program; its heredoc and arguments contained 'tree' and 'tree_shape'. Cause inferred from the message, guard code not read. Agents working on tree generation may hit it again.
