#!/usr/bin/env python3
"""CMake and JDK 25 for a native build, wherever this computer has them, so nobody sets CMAKE or JAVA_HOME by hand.

What the caller set and works wins; then PATH; then the usual folders (on Windows also Visual Studio's own CMake).
An old Java is often first on PATH, so its version is checked. Looking takes well under a second: nothing is cached
that could go stale.

Usage:
  python3 scripts/build_tools.py           # what it finds; exit 1 with what to install when one is missing
  eval "$(python3 scripts/build_tools.py --export)"    # CMAKE, JAVA_HOME and PATH for the shell (Git Bash too)
"""

from __future__ import annotations

import os
import re
import shlex
import shutil
import sys
from pathlib import Path

JAVA = 25  # Horizon's build needs it
WINDOWS = os.name == "nt"
EXE = ".exe" if WINDOWS else ""


def numbers(path: Path) -> tuple[int, ...]:
    return tuple(int(n) for n in re.findall(r"\d+", path.as_posix()))


def java_major(home: Path) -> int:
    """From the JDK's own `release` file, which costs no process; 0 for a folder that is no JDK."""
    if not (home / "bin" / f"javac{EXE}").is_file():
        return 0
    try:
        found = re.search(r'JAVA_VERSION="(?:1\.)?(\d+)', (home / "release").read_text(encoding="utf-8", errors="replace"))
    except OSError:
        return 0
    return int(found[1]) if found else 0


def find_java() -> Path | None:
    first = [Path(os.environ["JAVA_HOME"])] if os.environ.get("JAVA_HOME") else []
    if on_path := shutil.which("java"):
        first.append(Path(on_path).resolve().parents[1])
    if WINDOWS:
        programs = Path(os.environ.get("ProgramFiles", r"C:\Program Files"))
        installed = [home for vendor in ("Eclipse Adoptium", "Java", "Microsoft", "Zulu", "Amazon Corretto", "BellSoft")
                     for home in (programs / vendor).glob("*")]
    else:
        installed = [*Path("/Library/Java/JavaVirtualMachines").glob("*/Contents/Home"), *Path("/usr/lib/jvm").glob("*"),
                     *Path("/opt/homebrew/opt").glob("openjdk*"), *Path("/usr/local/opt").glob("openjdk*")]
    fit = [home for home in [*first, *sorted(installed, key=numbers, reverse=True)] if java_major(home) >= JAVA]
    return next((home for home in fit if java_major(home) == JAVA), fit[0] if fit else None)


def find_cmake() -> Path | None:
    found = [Path(os.environ["CMAKE"])] if os.environ.get("CMAKE") else []
    if on_path := shutil.which("cmake"):
        found.append(Path(on_path))
    if WINDOWS:
        for programs in filter(None, (os.environ.get("ProgramFiles"), os.environ.get("ProgramFiles(x86)"))):
            found.append(Path(programs, "CMake", "bin", "cmake.exe"))
            found += sorted(Path(programs, "Microsoft Visual Studio").glob(
                "*/*/Common7/IDE/CommonExtensions/Microsoft/CMake/CMake/bin/cmake.exe"), key=numbers, reverse=True)
    else:
        found += [Path("/opt/homebrew/bin/cmake"), Path("/usr/local/bin/cmake"),
                  Path("/Applications/CMake.app/Contents/bin/cmake")]
    return next((path for path in found if path.is_file()), None)


def shell_path(path: Path) -> str:
    """A PATH entry for the calling shell: Git Bash separates entries with `:`, so C:/x must be /c/x."""
    text = path.as_posix()
    return f"/{text[0].lower()}{text[2:]}" if WINDOWS and text[1:2] == ":" else text


def main() -> int:
    if sys.argv[1:] not in ([], ["--export"]):
        print(__doc__)
        return 0 if sys.argv[1:] in (["-h"], ["--help"]) else 2
    java, cmake = find_java(), find_cmake()
    missing = [text for found, text in ((cmake, "CMake (https://cmake.org/download, or Visual Studio's C++ CMake tools)"),
                                        (java, f"a JDK {JAVA} (https://adoptium.net)")) if not found]
    if missing:
        print(f"A native build needs {' and '.join(missing)}. If it is installed in an unusual folder, set "
              "CMAKE or JAVA_HOME to it.", file=sys.stderr)
        return 1
    if sys.argv[1:]:
        print(f"export CMAKE={shlex.quote(cmake.as_posix())} JAVA_HOME={shlex.quote(java.as_posix())} "
              f"PATH={shlex.quote(shell_path(cmake.parent) + ':' + shell_path(java / 'bin'))}:\"$PATH\"")
    else:
        print(f"CMake: {cmake.as_posix()}\nJDK {java_major(java)}: {java.as_posix()}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
