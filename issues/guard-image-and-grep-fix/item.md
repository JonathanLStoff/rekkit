---
created: 2026-12-24
updated: 2026-12-24
type: bug
status: fixed
priority: high
epic: self-improvement
labels: [guard, tooling]
closed: 2026-12-24
---

# Fix guard.py blocking PNG/JPG screenshot reads and Grep on >400-line files

## Description

Telemetry recorded 48 Haiku and 14 Opus hook denials. Two bugs in scripts/fleet/guard.py: (1) counts newlines inside binary images, blocking Read on tmp/qa/bc_engines.png (418 lines) and breaking visual/photo verification; (2) applies the 400-line whole-file Read limit to Grep calls (blocking crates/rekkit_core/src/lib.rs 6x and forcing raw Bash grep/sed workarounds). Exempt image/binary extensions and Grep tool calls from the 400-line Read check.

## Comments

### 2026-12-24T23:23:23Z · @agent

Exempted image extensions (.png/.jpg/.jpeg/.webp/.gif/.bmp/.ico/.svg) and Grep/Glob/Find tool calls from the 400-line big_read guard in scripts/fleet/guard.py; verified via targeted guard checks.
