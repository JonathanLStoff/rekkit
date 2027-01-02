"""Writes src/rom.rs: the list of every file of rom/ (native mods may not have a build script)."""
from pathlib import Path

HERE = Path(__file__).parent
TOP = HERE / "rom" / "rom"

files = sorted(p.relative_to(TOP).as_posix() for p in TOP.rglob("*") if p.is_file())
lines = "".join(
    f'    (\n        "{f}",\n        include_bytes!("../rom/rom/{f}"),\n    ),\n' for f in files
)
(HERE / "src" / "rom.rs").write_text(
    f"""//! What every computer comes with: the start-up program and the read-only folder `rom`.
//! Written by `gen_rom.py`.

pub const BIOS: &[u8] = include_bytes!("../rom/bios.lua");

#[rustfmt::skip]
pub const FILES: &[(&str, &[u8])] = &[
{lines}];
""",
    encoding="utf-8",
    newline="\n",
)
print(len(files), "files")
