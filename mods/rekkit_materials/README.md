# Rekkit Core (`rekkit_materials`)

The ores, ingots, dusts, nuggets, gears, plates, gems and metal blocks that the Rekkit mods share, each once.

A mod that uses one of them names this mod in `content/horizon-mod.toml`:

```toml
[dependencies]
rekkit_materials = { version = ">=0.1.0", reason = "Its ores and ingots" }
```

Recipes use the shared tag (`#c:ingots/silver`); a result or a drop names the item (`rekkit_materials:silver_ingot`).
