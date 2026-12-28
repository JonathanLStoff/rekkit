"""Sprites a mod makes while the game loads, from the textures of the player's own Minecraft and resource packs.

`content/assets/minecraft/atlases/blocks.json` (or items.json) lists them, and the mod's `sprite_source_read` hook
draws each: {"type": "<mod>:faded", "texture": "minecraft:block/obsidian", "sprite": "<mod>:block/shrouded_obsidian",
"alpha": 28} is that texture with every pixel's alpha times 28/255. No Minecraft pixel is shipped."""
from __future__ import annotations

import json
from pathlib import Path

ATLASES = ("blocks", "items")


def read(mod_dir: Path) -> tuple[dict[str, dict], list[str]]:
    """(sprite id -> its entry, what is wrong with the entries)."""
    mod, found, wrong = mod_dir.name, {}, []
    hooks = "".join(p.read_text(encoding="utf-8") for p in sorted((mod_dir / "hooks" / "src").rglob("*.rs")))
    for atlas in ATLASES:
        path = mod_dir / "content" / "assets" / "minecraft" / "atlases" / f"{atlas}.json"
        if not path.is_file():
            continue
        where = f"atlases/{atlas}.json"
        try:
            sources = json.loads(path.read_text(encoding="utf-8"))["sources"]
        except (OSError, ValueError, KeyError, TypeError) as exc:
            wrong.append(f"{where}: not an atlas definition ({type(exc).__name__}: {exc})")
            continue
        for entry in sources if isinstance(sources, list) else []:
            kind = str(entry.get("type", "")) if isinstance(entry, dict) else ""
            if not kind.startswith(f"{mod}:"):
                continue  # vanilla's own source types
            sprite, texture, alpha = entry.get("sprite"), entry.get("texture"), entry.get("alpha")
            if not (isinstance(sprite, str) and sprite.startswith(f"{mod}:") and isinstance(texture, str) and ":" in texture
                    and type(alpha) is int and 0 < alpha <= 255):
                wrong.append(f'{where}: a {kind} entry needs "sprite" ({mod}:...), "texture" (ns:path) and "alpha" (1 to 255): '
                             f"{json.dumps(entry)[:160]}")
            elif sprite in found:
                wrong.append(f"{where}: {sprite} is listed twice")
            elif (mod_dir / "content" / "assets" / mod / "textures" / f"{sprite.partition(':')[2]}.png").is_file():
                wrong.append(f"{where}: {sprite} is also a PNG file of the mod; keep one of the two")
            elif "sprite_source_read" not in hooks or kind.partition(":")[2] not in hooks:
                wrong.append(f"{where}: no hook of the mod makes {kind} sprites (register_sprite_sources, sprite_source_read)")
            else:
                found[sprite] = entry
    return found, wrong
