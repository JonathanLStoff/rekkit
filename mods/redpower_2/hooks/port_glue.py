#!/usr/bin/env python3
"""Derive the 26.4.1 copies of the engine-neutral glue from native/, so the two never drift.

    port_glue.py    rewrite hooks/src/glue/{logistics,machines,movers,tubes}.rs

Edit the files in native/, then run this. The other glue modules (bridge, world, power, gates,
computer, ...) differ more between the engines and are kept by hand.
"""
import subprocess
from pathlib import Path

MOD = Path(__file__).resolve().parent.parent
FILES = ("logistics", "machines", "movers", "tubes")
SWAPS = (
    ("use super::rp2;\n", ""),
    ("use rp2::Direction;\n", "use rp2;\nuse rp2::Direction;\n"),
    ("type Game<'a> = super::super::Game<'a>;\n", "use crate::Game;\n"),
    ("type Entity = super::super::ModBlockEntity;\n", "use crate::Entity;\n"),
    ("type Face = horizon_core::geometry::Direction;\n", "use mod_api::Direction as Face;\n"),
    ("bridge::entity(entity)", "bridge::entity(game, entity)"),
    ("bridge::store(&before", "bridge::store(game, &before"),
    ("conductor(entity, 4.0)", "conductor(&entity.nbt, 4.0)"),
    ("put_conductor(entity, ", "put_conductor(&mut entity.nbt, "),
    ("game.world.game_time", "game.game_time()"),
    ("fn read(game: &Game,", "fn read(game: &mut Game,"),
    ("game.native_container_slots(game.dim.id(), pos, face)", "game.native_container_slots(pos, face)"),
    ("s.stack.as_ref().filter(|_| s.can_take).map(bridge::stack)", "s.stack.as_ref().map(bridge::stack)"),
    ("        let dim = game.dim.id();\n", ""),
    ("game.native_extract_item(dim, ", "game.native_extract_item("),
)


def main():
    for name in FILES:
        text = (MOD / "native" / f"{name}.rs").read_text()
        for old, new in SWAPS:
            text = text.replace(old, new)
        out = MOD / "hooks" / "src" / "glue" / f"{name}.rs"
        out.write_text(text)
        subprocess.run(["rustfmt", "--edition", "2024", str(out)], check=True)
        print("wrote", out.relative_to(MOD))


main()
