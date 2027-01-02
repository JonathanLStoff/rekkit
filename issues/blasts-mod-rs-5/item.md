---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: icbm-3-code
closed: 2026-12-28
---

# blasts/mod.rs: blast_of has no arms for Antimatter and RedMatter

Add Kind::Antimatter => Box::new(antimatter::Antimatter::new(destroy_bedrock)) and Kind::RedMatter => Box::new(red_matter::RedMatter::new()) so these blasts can start. Antimatter needs the Destroy Bedrock config passed in Source.
