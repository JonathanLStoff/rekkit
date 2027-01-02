#!/usr/bin/env python3
"""Cross-platform preflight check and auto-bootstrapper for Rekkit (`make workit`).

Pure Python 3.11+ standard library only so it runs BEFORE bash, git, rust, java,
make, or claude exist on a fresh Windows, macOS, or Linux machine.

Goal: a new contributor only needs:
  1. Python 3.11+
  2. Minecraft: Java Edition 26.4.1 (launched once in the official launcher)

Everything else (Git/Bash, C compiler/linker, Linux audio/udev/Xvfb libs, Rust
1.90+, JDK 25, Pillow, Claude Code CLI, make, rsvg-convert, issuectl) is checked
and auto-installed here before any step can crash. Human-only blockers (missing
Minecraft 26.4.1, unsigned-in Claude CLI, macOS Xcode CLT dialog, or Windows
long-path setting) stop cleanly with exact instructions.
"""
from __future__ import annotations

import argparse
import glob
import json
import os
import re
import shlex
import shutil
import subprocess
import sys
from pathlib import Path

for _stream in (sys.stdout, sys.stderr):
    try:
        _stream.reconfigure(encoding="utf-8", errors="replace")
    except Exception:
        pass

if sys.version_info < (3, 11):
    hint = (
        "winget install Python.Python.3.13" if sys.platform.startswith("win")
        else "brew install python@3.13" if sys.platform == "darwin"
        else "sudo apt install python3.12   (or your distro's python3.11+)"
    )
    sys.exit(
        f"[preflight] FAIL: Python 3.11+ is required (found {sys.version.split()[0]}).\n"
        f"  Install it with: {hint}"
    )

ROOT = Path(__file__).resolve().parents[1]
WINDOWS = sys.platform.startswith("win")
MACOS = sys.platform == "darwin"
LINUX = sys.platform.startswith("linux")
GAME_VERSION = "26.4.1"
MIN_RUST = (1, 90)
MIN_JAVA = 25


def refresh_path() -> None:
    """Refresh PATH from Windows Registry + common install locations across OSes."""
    parts: list[str] = []
    if WINDOWS:
        try:
            import winreg

            for hive, subkey in (
                (winreg.HKEY_LOCAL_MACHINE, r"SYSTEM\CurrentControlSet\Control\Session Manager\Environment"),
                (winreg.HKEY_CURRENT_USER, r"Environment"),
            ):
                try:
                    with winreg.OpenKey(hive, subkey) as k:
                        val, _ = winreg.QueryValueEx(k, "Path")
                        for entry in os.path.expandvars(str(val)).split(os.pathsep):
                            if entry:
                                parts.append(entry)
                except OSError:
                    pass
        except ImportError:
            pass
        home = Path.home()
        pf = Path(os.environ.get("ProgramFiles", r"C:\Program Files"))
        pf86 = Path(os.environ.get("ProgramFiles(x86)", r"C:\Program Files (x86)"))
        local_app = Path(os.environ.get("LOCALAPPDATA", str(home / "AppData" / "Local")))
        extra_win = [
            home / ".cargo" / "bin",
            home / ".local" / "bin",
            pf / "Git" / "cmd",
            pf / "Git" / "bin",
            pf / "Git" / "usr" / "bin",
            local_app / "Programs" / "Git" / "cmd",
            local_app / "Programs" / "Git" / "bin",
            pf86 / "GnuWin32" / "bin",
        ]
        for pat in (
            str(pf / "Eclipse Adoptium" / "jdk-25*" / "bin"),
            str(pf / "Java" / "jdk-25*" / "bin"),
            str(pf / "Microsoft" / "jdk-25*" / "bin"),
        ):
            for match in sorted(glob.glob(pat), reverse=True):
                extra_win.append(Path(match))
        for p in extra_win:
            if p.is_dir():
                parts.append(str(p))
    else:
        home = Path.home()
        extra_unix = [
            home / ".cargo" / "bin",
            home / ".local" / "bin",
            Path("/opt/homebrew/bin"),
            Path("/opt/homebrew/sbin"),
            Path("/usr/local/bin"),
        ]
        if MACOS:
            for jv in ("25", "26"):
                r = subprocess.run(["/usr/libexec/java_home", "-v", jv], capture_output=True, text=True)
                if r.returncode == 0 and r.stdout.strip():
                    jh = Path(r.stdout.strip())
                    os.environ["JAVA_HOME"] = str(jh)
                    extra_unix.insert(0, jh / "bin")
                    break
            for opt in (Path("/opt/homebrew/opt/openjdk@25/bin"), Path("/usr/local/opt/openjdk@25/bin")):
                if opt.is_dir():
                    extra_unix.insert(0, opt)
        for p in extra_unix:
            if p.is_dir():
                parts.append(str(p))

    current = os.environ.get("PATH", "").split(os.pathsep)
    seen: set[str] = set()
    merged: list[str] = []
    for entry in [*parts, *current]:
        norm = entry.strip()
        if not norm:
            continue
        key = norm.lower() if WINDOWS else norm
        if key not in seen:
            seen.add(key)
            merged.append(norm)
    os.environ["PATH"] = os.pathsep.join(merged)


def run(cmd: list[str], capture: bool = False, check: bool = False) -> subprocess.CompletedProcess:
    args = [str(c) for c in cmd]
    args[0] = shutil.which(args[0]) or args[0]
    return subprocess.run(
        args,
        cwd=ROOT,
        capture_output=capture,
        text=True,
        encoding="utf-8",
        errors="replace",
        check=check,
    )


def version_out(cmd: list[str]) -> str:
    if not shutil.which(cmd[0]):
        return ""
    try:
        r = run(cmd, capture=True)
        return (r.stdout + r.stderr).strip()
    except OSError:
        return ""


def pkg_manager() -> str | None:
    if WINDOWS:
        return "winget" if shutil.which("winget") else None
    if MACOS:
        return "brew" if shutil.which("brew") else None
    for pm in ("apt-get", "dnf", "pacman", "zypper"):
        if shutil.which(pm):
            return pm
    return None


def install_pkg(
    label: str,
    *,
    winget_id: str = "",
    winget_extra: list[str] | None = None,
    brew_args: list[str] | None = None,
    apt_pkgs: list[str] | None = None,
    dnf_pkgs: list[str] | None = None,
    pacman_pkgs: list[str] | None = None,
    zypper_pkgs: list[str] | None = None,
) -> bool:
    pm = pkg_manager()
    if pm == "winget" and winget_id:
        cmd = [
            "winget", "install", "--id", winget_id, "-e",
            "--accept-source-agreements", "--accept-package-agreements",
            *(winget_extra or []),
        ]
        print(f"  -> Installing {label} via winget ({winget_id})...", flush=True)
        r = run(cmd)
        refresh_path()
        return r.returncode == 0
    if pm == "brew" and brew_args:
        print(f"  -> Installing {label} via Homebrew...", flush=True)
        r = run(["brew", "install", *brew_args])
        refresh_path()
        return r.returncode == 0
    if pm == "apt-get" and apt_pkgs:
        print(f"  -> Installing {label} via apt-get...", flush=True)
        sudo = ["sudo"] if (os.geteuid() != 0 and shutil.which("sudo")) else []
        run([*sudo, "apt-get", "update", "-qq"])
        r = run([*sudo, "apt-get", "install", "-y", *apt_pkgs])
        refresh_path()
        return r.returncode == 0
    if pm == "dnf" and dnf_pkgs:
        print(f"  -> Installing {label} via dnf...", flush=True)
        sudo = ["sudo"] if (os.geteuid() != 0 and shutil.which("sudo")) else []
        r = run([*sudo, "dnf", "install", "-y", *dnf_pkgs])
        refresh_path()
        return r.returncode == 0
    if pm == "pacman" and pacman_pkgs:
        print(f"  -> Installing {label} via pacman...", flush=True)
        sudo = ["sudo"] if (os.geteuid() != 0 and shutil.which("sudo")) else []
        r = run([*sudo, "pacman", "-S", "--noconfirm", "--needed", *pacman_pkgs])
        refresh_path()
        return r.returncode == 0
    if pm == "zypper" and zypper_pkgs:
        print(f"  -> Installing {label} via zypper...", flush=True)
        sudo = ["sudo"] if (os.geteuid() != 0 and shutil.which("sudo")) else []
        r = run([*sudo, "zypper", "--non-interactive", "install", *zypper_pkgs])
        refresh_path()
        return r.returncode == 0
    return False


def find_bash() -> str | None:
    if WINDOWS:
        candidates = [
            Path(os.environ.get("ProgramFiles", r"C:\Program Files")) / "Git" / "bin" / "bash.exe",
            Path(os.environ.get("ProgramFiles", r"C:\Program Files")) / "Git" / "usr" / "bin" / "bash.exe",
            Path(os.environ.get("LOCALAPPDATA", "")) / "Programs" / "Git" / "bin" / "bash.exe",
        ]
        for c in candidates:
            if c.is_file():
                return str(c)
        found = shutil.which("bash")
        if found and "system32" not in found.lower():
            return found
        return None
    return shutil.which("bash")


def have_linker() -> bool:
    if not WINDOWS:
        return bool(shutil.which("cc"))
    if "windows-gnu" in version_out(["rustc", "-vV"]):
        return bool(shutil.which("gcc"))
    if shutil.which("link"):
        return True
    vswhere = Path(
        os.environ.get("ProgramFiles(x86)", r"C:\Program Files (x86)"),
        "Microsoft Visual Studio", "Installer", "vswhere.exe",
    )
    if not vswhere.is_file():
        return False
    r = run(
        [str(vswhere), "-latest", "-products", "*",
         "-requires", "Microsoft.VisualStudio.Component.VC.Tools.x86.x64",
         "-property", "installationPath"],
        capture=True,
    )
    return bool(r.stdout.strip())


def rust_version() -> tuple[int, int] | None:
    out = version_out(["rustc", "--version"])
    m = re.search(r"(\d+)\.(\d+)", out)
    if not m or not shutil.which("cargo"):
        return None
    return int(m.group(1)), int(m.group(2))


def java_major() -> int | None:
    out = version_out(["java", "-version"])
    m = re.search(r'version "(\d+)', out)
    return int(m.group(1)) if m else None


def find_minecraft_dir(explicit: str | None = None) -> tuple[Path, bool, list[str]]:
    """Locate the official Minecraft directory and verify GAME_VERSION is installed."""
    candidates: list[Path] = []
    if explicit:
        candidates.append(Path(explicit).expanduser())
    if os.environ.get("HORIZON_MINECRAFT_DIR"):
        candidates.append(Path(os.environ["HORIZON_MINECRAFT_DIR"]).expanduser())
    if MACOS:
        candidates.append(Path.home() / "Library" / "Application Support" / "minecraft")
    elif WINDOWS:
        candidates.append(Path(os.environ.get("APPDATA", "")) / ".minecraft")
    else:
        candidates.append(Path.home() / ".minecraft")
        candidates.append(Path.home() / ".var" / "app" / "com.mojang.Minecraft" / ".minecraft")

    def has_version(d: Path) -> bool:
        v = d / "versions" / GAME_VERSION
        return (v / f"{GAME_VERSION}.json").is_file() and (v / f"{GAME_VERSION}.jar").is_file()

    def list_versions(d: Path) -> list[str]:
        vroot = d / "versions"
        if not vroot.is_dir():
            return []
        found = []
        for child in sorted(vroot.iterdir()):
            if child.is_dir() and (child / f"{child.name}.jar").is_file():
                found.append(child.name)
        return found

    for c in candidates:
        if has_version(c):
            return c, True, list_versions(c)

    primary = next((c for c in candidates if c.is_dir()), candidates[0])
    return primary, False, list_versions(primary)


def have_prepared_resources() -> bool:
    return bool(list(ROOT.glob(f"target/e2e/source/*/.local/horizon-client/{GAME_VERSION}/horizon-resources.json")))


def long_paths_enabled() -> bool:
    if not WINDOWS:
        return True
    try:
        import winreg

        with winreg.OpenKey(winreg.HKEY_LOCAL_MACHINE, r"SYSTEM\CurrentControlSet\Control\FileSystem") as key:
            return winreg.QueryValueEx(key, "LongPathsEnabled")[0] == 1
    except OSError:
        return False


def claude_logged_in() -> tuple[bool, str]:
    if not shutil.which("claude"):
        return False, "not installed"
    r = run(["claude", "auth", "status"], capture=True)
    text = (r.stdout or "").strip()
    if text:
        try:
            data = json.loads(text)
            if data.get("loggedIn") is True:
                return True, str(data.get("authMethod") or "logged in")
            return False, "not signed in"
        except ValueError:
            pass
    if r.returncode == 0 and "true" in text.lower():
        return True, "logged in"
    return False, "not signed in"


def install_claude() -> bool:
    print("  -> Installing Claude Code CLI via official installer...", flush=True)
    if WINDOWS:
        r = run(["powershell", "-NoProfile", "-ExecutionPolicy", "Bypass", "-Command",
                 "irm https://claude.ai/install.ps1 | iex"])
        if r.returncode != 0:
            install_pkg("Claude Code", winget_id="Anthropic.ClaudeCode")
    else:
        r = run(["bash", "-c", "curl -fsSL https://claude.ai/install.sh | bash"])
    refresh_path()
    return bool(shutil.which("claude"))


def install_rust() -> bool:
    print("  -> Installing Rust (rustup)...", flush=True)
    if WINDOWS:
        install_pkg("Rust (rustup)", winget_id="Rustlang.Rustup")
        if shutil.which("rustup"):
            run(["rustup", "default", "stable"])
    else:
        run(["bash", "-c", "curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y"])
    refresh_path()
    rv = rust_version()
    if rv and rv < MIN_RUST and shutil.which("rustup"):
        print(f"  -> Updating Rust ({rv[0]}.{rv[1]} < {MIN_RUST[0]}.{MIN_RUST[1]}) via rustup...", flush=True)
        run(["rustup", "update", "stable"])
        refresh_path()
    return bool(rust_version() and rust_version() >= MIN_RUST)


def write_env_exports(path: Path, mc_dir: Path | None) -> None:
    lines = []
    if WINDOWS:
        # Convert PATH entries to POSIX format for Git Bash sourcing
        posix_entries = []
        for entry in os.environ.get("PATH", "").split(os.pathsep):
            if not entry:
                continue
            p = entry.replace("\\", "/")
            if len(p) >= 2 and p[1] == ":":
                p = f"/{p[0].lower()}{p[2:]}"
            posix_entries.append(p)
        lines.append(f'export PATH={shlex.quote(":".join(posix_entries))}')
    else:
        lines.append(f'export PATH={shlex.quote(os.environ.get("PATH", ""))}')
    if os.environ.get("JAVA_HOME"):
        lines.append(f'export JAVA_HOME={shlex.quote(os.environ["JAVA_HOME"])}')
    if mc_dir and mc_dir.is_dir():
        lines.append(f'export HORIZON_MINECRAFT_DIR={shlex.quote(str(mc_dir))}')
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")


def main() -> int:
    ap = argparse.ArgumentParser(description="Rekkit cross-platform preflight and auto-bootstrapper.")
    ap.add_argument("--check", action="store_true", help="Report status only; install nothing.")
    ap.add_argument("--dry-run", action="store_true", help="Same as --check for dry-run previews.")
    ap.add_argument("--bootstrap", action="store_true", help="Auto-install missing machine tools before failing.")
    ap.add_argument("--asset-tool", default="claude", choices=("claude", "agy"), help="Asset converter CLI.")
    ap.add_argument("--minecraft-dir", default=None, help="Override official Minecraft directory.")
    ap.add_argument("--allow-no-minecraft", action="store_true", help="Warn instead of blocking if MC 26.4.1 is missing.")
    ap.add_argument("--write-env", default=None, help="Write bash export lines for refreshed PATH/JAVA_HOME/MC.")
    ap.add_argument("--print-bash", action="store_true", help="Only print resolved bash executable path and exit.")
    ap.add_argument("--launch", action="store_true", help="Run preflight+bootstrap, then exec scripts/qa/run-workit.sh.")
    args, passthrough = ap.parse_known_args()

    refresh_path()

    if args.print_bash:
        b = find_bash()
        if not b:
            return 1
        print(b)
        return 0

    do_install = (args.bootstrap or args.launch) and not args.check and not args.dry_run
    blockers: list[str] = []
    warnings: list[str] = []

    def ok(name: str, detail: str = "") -> None:
        print(f"  [OK]   {name:<22} {detail}", flush=True)

    def warn(name: str, detail: str) -> None:
        warnings.append(f"{name}: {detail}")
        print(f"  [WARN] {name:<22} {detail}", flush=True)

    def fail(name: str, detail: str) -> None:
        blockers.append(f"{name}: {detail}")
        print(f"  [NEED] {name:<22} {detail}", flush=True)

    print(f"=== [preflight] Rekkit environment check ({sys.platform}) ===", flush=True)

    # 1. Python + pip/venv + Pillow + git checkout check
    ok("Python", f"{sys.version.split()[0]} ({sys.executable})")
    if not (ROOT / ".git").exists():
        fail("Git checkout", "this folder is missing `.git` (downloaded as ZIP?). Clone with: git clone https://github.com/JonathanLStoff/rekkit.git")
    try:
        import PIL  # noqa: F401
        ok("Python Pillow", "installed")
    except ImportError:
        if do_install:
            if LINUX and run([sys.executable, "-m", "pip", "--version"], capture=True).returncode != 0:
                install_pkg(
                    "Python pip & venv",
                    apt_pkgs=["python3-pip", "python3-venv"],
                    dnf_pkgs=["python3-pip"],
                    pacman_pkgs=["python-pip"],
                    zypper_pkgs=["python3-pip"],
                )
            print("  -> Installing Pillow via pip...", flush=True)
            r = run([sys.executable, "-m", "pip", "install", "--user", "--break-system-packages", "-q", "pillow"])
            if r.returncode != 0:
                r = run([sys.executable, "-m", "pip", "install", "--user", "-q", "pillow"])
            if r.returncode != 0:
                r = run([sys.executable, "-m", "pip", "install", "-q", "pillow"])
            if r.returncode == 0:
                ok("Python Pillow", "installed now")
            else:
                fail("Python Pillow", f"run `{sys.executable} -m pip install pillow`")
        else:
            warn("Python Pillow", "missing (auto-installed on run)")

    # 2. Minecraft 26.4.1 (check UPFRONT — one of the two human prerequisites!)
    mc_dir, mc_ok, mc_versions = find_minecraft_dir(args.minecraft_dir)
    if have_prepared_resources():
        ok(f"Minecraft {GAME_VERSION}", "Horizon game resources already prepared")
    elif mc_ok:
        ok(f"Minecraft {GAME_VERSION}", f"found in {mc_dir}")
    else:
        seen = f" (installed versions found: {', '.join(mc_versions[-5:])})" if mc_versions else ""
        msg = (
            f"version {GAME_VERSION} not found in {mc_dir / 'versions' / GAME_VERSION}{seen}. "
            f"Open the official Minecraft Launcher (minecraft.net/download), select Java Edition {GAME_VERSION}, "
            f"click Play once, quit, then re-run. (Custom folder: set HORIZON_MINECRAFT_DIR)"
        )
        if args.allow_no_minecraft or args.dry_run:
            warn(f"Minecraft {GAME_VERSION}", msg)
        else:
            fail(f"Minecraft {GAME_VERSION}", msg)

    # 3. Git + Bash
    if not shutil.which("git") or not find_bash():
        if do_install:
            install_pkg(
                "Git & Bash",
                winget_id="Git.Git",
                brew_args=["git"],
                apt_pkgs=["git", "bash", "curl"],
                dnf_pkgs=["git", "bash", "curl"],
                pacman_pkgs=["git", "bash", "curl"],
                zypper_pkgs=["git", "bash", "curl"],
            )
    bash_bin = find_bash()
    if shutil.which("git") and bash_bin:
        ok("Git & Bash", f"{bash_bin}")
        if WINDOWS:
            run(["git", "config", "--local", "core.longpaths", "true"], capture=True)
    else:
        hint = "https://git-scm.com/download/win" if WINDOWS else "install git + bash"
        fail("Git & Bash", f"missing; install Git ({hint}) and re-run")

    # 4. C Compiler / Linker + Linux native libs
    if not have_linker():
        if do_install:
            if WINDOWS:
                install_pkg(
                    "MSVC C++ Build Tools",
                    winget_id="Microsoft.VisualStudio.2022.BuildTools",
                    winget_extra=[
                        "--override",
                        "--add Microsoft.VisualStudio.Workload.VCTools --includeRecommended --passive",
                    ],
                )
            elif MACOS:
                print("  -> Triggering macOS Xcode Command Line Tools installer...", flush=True)
                run(["xcode-select", "--install"])
            else:
                install_pkg(
                    "C toolchain",
                    apt_pkgs=["build-essential", "curl"],
                    dnf_pkgs=["gcc", "gcc-c++", "make", "curl"],
                    pacman_pkgs=["base-devel", "curl"],
                    zypper_pkgs=["gcc", "gcc-c++", "make", "curl"],
                )
    if have_linker():
        ok("C compiler/linker", "ready")
    else:
        hint = (
            "winget install Microsoft.VisualStudio.2022.BuildTools (select Desktop C++ workload)"
            if WINDOWS else "finish the `xcode-select --install` popup, then re-run"
            if MACOS else "install build-essential / gcc"
        )
        fail("C compiler/linker", f"missing; {hint}")

    if LINUX:
        def linux_libs_ok() -> bool:
            if not shutil.which("pkg-config"):
                return False
            return all(run(["pkg-config", "--exists", lib], capture=True).returncode == 0 for lib in ("alsa", "libudev"))

        if not linux_libs_ok() and do_install:
            install_pkg(
                "Linux Horizon libs (pkg-config/ALSA/udev)",
                apt_pkgs=["pkg-config", "libasound2-dev", "libudev-dev"],
                dnf_pkgs=["pkgconf-pkg-config", "alsa-lib-devel", "systemd-devel"],
                pacman_pkgs=["pkgconf", "alsa-lib", "systemd-libs"],
                zypper_pkgs=["pkg-config", "alsa-devel", "libudev-devel"],
            )
        if linux_libs_ok():
            ok("Linux audio/udev", "pkg-config, alsa, libudev present")
        else:
            fail("Linux audio/udev", "install pkg-config + libasound2-dev + libudev-dev")

        if not os.environ.get("DISPLAY") and not os.environ.get("WAYLAND_DISPLAY") and not shutil.which("Xvfb"):
            if do_install:
                install_pkg("Xvfb (headless display)", apt_pkgs=["xvfb"], dnf_pkgs=["xorg-x11-server-Xvfb"], pacman_pkgs=["xorg-server-xvfb"])
            if shutil.which("Xvfb"):
                ok("Linux display", "Xvfb available for headless live tests")
            else:
                warn("Linux display", "no DISPLAY/WAYLAND_DISPLAY/Xvfb; live game tests need a desktop or Xvfb")

    # 5. Rust >= 1.90
    rv = rust_version()
    if not rv or rv < MIN_RUST:
        if do_install:
            install_rust()
            rv = rust_version()
    if rv and rv >= MIN_RUST:
        ok("Rust", f"{rv[0]}.{rv[1]}+")
    else:
        fail("Rust", f"needs Rust {MIN_RUST[0]}.{MIN_RUST[1]}+ (https://rustup.rs)")

    # 6. JDK 25+ (needed for horizon-prepare & Vineflower)
    jm = java_major()
    if not jm or jm < MIN_JAVA:
        if do_install:
            install_pkg(
                "JDK 25",
                winget_id="EclipseAdoptium.Temurin.25.JDK",
                brew_args=["--cask", "temurin@25"],
                apt_pkgs=["openjdk-25-jdk"],
                dnf_pkgs=["java-25-openjdk-devel"],
                pacman_pkgs=["jdk-openjdk"],
                zypper_pkgs=["java-25-openjdk-devel"],
            )
            jm = java_major()
    if jm and jm >= MIN_JAVA:
        ok("Java JDK", f"JDK {jm}")
    else:
        found_str = f"found JDK {jm}" if jm else "missing"
        extra_hint = " or `brew install --cask temurin@25`" if MACOS else ""
        fail("Java JDK", f"{found_str}; JDK {MIN_JAVA}+ is required to prepare Minecraft {GAME_VERSION} resources (https://adoptium.net{extra_hint})")

    # 7. Claude Code CLI (auto-install + login check) & optional agy
    if not shutil.which("claude") and do_install:
        install_claude()
    if shutil.which("claude"):
        logged, auth_info = claude_logged_in()
        if logged:
            ok("Claude Code CLI", f"installed & signed in ({auth_info})")
        elif args.dry_run:
            warn("Claude Code CLI", "installed, not signed in yet (run `claude` once to log in)")
        else:
            fail("Claude Code CLI", "installed, but not signed in. Run `claude` once in this terminal to log in, then re-run.")
    else:
        fail("Claude Code CLI", "missing; install via https://claude.ai/code then run `claude` once to sign in")

    if args.asset_tool == "agy":
        if shutil.which("agy"):
            ok("agy CLI", "installed")
        else:
            fail("agy CLI", "missing (required because ASSET_TOOL=agy)")

    # 8. Helper tools (make, rsvg-convert, issuectl)
    if not shutil.which("make") and do_install:
        install_pkg("make", winget_id="ezwinports.make", brew_args=["make"], apt_pkgs=["make"], dnf_pkgs=["make"], pacman_pkgs=["make"])
    if shutil.which("make"):
        ok("make", "installed")
    else:
        warn("make", "optional (workit.cmd / workit.sh work without make)")

    if not shutil.which("rsvg-convert") and do_install and not WINDOWS:
        install_pkg("rsvg-convert", brew_args=["librsvg"], apt_pkgs=["librsvg2-bin"], dnf_pkgs=["librsvg2-tools"], pacman_pkgs=["librsvg"])
    if shutil.which("rsvg-convert"):
        ok("rsvg-convert", "installed")

    if not shutil.which("issuectl") and do_install and shutil.which("cargo"):
        print("  -> Installing issuectl via cargo...", flush=True)
        run(["cargo", "install", "issuectl"])
        refresh_path()
    if shutil.which("issuectl"):
        ok("issuectl", "installed")
    else:
        warn("issuectl", "missing (auto-installed via `cargo install issuectl` on run)")

    # 9. Windows Long Paths check
    if WINDOWS and not long_paths_enabled():
        if len(str(ROOT)) > 35:
            warn(
                "Windows long paths",
                "disabled in Windows Registry (Horizon unpacks deep paths). In Admin PowerShell run: "
                "New-ItemProperty HKLM:\\SYSTEM\\CurrentControlSet\\Control\\FileSystem -Name LongPathsEnabled -Value 1 -PropertyType DWORD -Force",
            )

    if args.write_env:
        write_env_exports(Path(args.write_env), mc_dir if mc_ok else None)

    if blockers:
        print("\n=== [preflight] Stopping before workit so nothing crashes later ===", flush=True)
        for i, b in enumerate(blockers, 1):
            print(f"  {i}. {b}", flush=True)
        return 1

    print("=== [preflight] All required prerequisites verified! ===", flush=True)

    if args.launch:
        bash_path = find_bash()
        if not bash_path:
            print("[preflight] FAIL: bash not found after bootstrap.", file=sys.stderr)
            return 1
        env_file = ROOT / "tmp" / "qa" / "preflight.env"
        write_env_exports(env_file, mc_dir if mc_ok else None)
        launch_env = dict(os.environ)
        launch_env["REKKIT_PREFLIGHT_DONE"] = "1"
        if mc_ok:
            launch_env["HORIZON_MINECRAFT_DIR"] = str(mc_dir)
        cmd = [bash_path, str(ROOT / "scripts" / "qa" / "run-workit.sh")]
        if args.dry_run:
            cmd.append("--dry-run")
        if args.asset_tool != "claude":
            cmd.extend(["--asset-tool", args.asset_tool])
        cmd.extend(passthrough)
        return subprocess.run(cmd, cwd=ROOT, env=launch_env).returncode

    return 0


if __name__ == "__main__":
    raise SystemExit(main())
