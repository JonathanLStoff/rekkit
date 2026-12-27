#!/usr/bin/env python3
"""Fetch legacy Minecraft modpack mods and extract each mod JAR's assets.

Tekkit Classic comes from two places: its server pack (the MCPC/Bukkit server ports, classes only)
into assets/tekkit/mods/, and its client build from Technic's Solder API (the original mods with
their textures and sounds, plus the pack's configs) into assets/tekkit/client/.

Only mod/coremod JARs and asset files are copied to the output tree. The
original pack archives and download cache are kept separately under --cache.
Uses only the Python standard library.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import re
import shutil
import ssl
import sys
import time
import urllib.error
import urllib.parse
import urllib.request
import zipfile
from pathlib import Path, PurePosixPath
from typing import Any

# Disable SSL certificate verification
SSL_CONTEXT = ssl._create_unverified_context()
USER_AGENT = "legacy-modpack-assets-fetcher/1.0 (local mod research)"

PACKS = {
    "tekkit": {
        "display": "Tekkit Classic",
        "minecraft": "1.2.5",
        "version": "3.1.2",
        "kind": "zip",
        "url": "https://servers.technicpack.net/Technic/servers/tekkit/Tekkit_Server_3.1.2.zip",
        "archive": "Tekkit_Server_3.1.2.zip",
        # The client build: every mod zip of this pack build, with Solder's MD5 for each.
        "client_api_url": "https://solder.technicpack.net/api/modpack/tekkit/3.1.2",
        "notes": [
            "mods/ holds the server pack's archives: MCPC/Bukkit server ports, classes only (no art or sound).",
            "client/ holds the client build from Technic's Solder API: client/mods/ are the original mods with "
            "their textures and sounds at the archive root (1.2.5 layout, not assets/), client/config/ and "
            "client/*/config/ the pack's configs, client/bin/modpack.jar the pack's base mods.",
        ],
    },
    "direwolf20": {
        "display": "Direwolf20",
        "minecraft": "1.4.7",
        "version": "5.3.2",
        "kind": "ftb-api",
        "pack_id": 70,
        "version_id": 185,
        "api_url": "https://api.feed-the-beast.com/v1/modpacks/public/modpack/70/185",
    },
    "agrarian": {
        "display": "Agrarian Skies 2",
        "minecraft": "1.7.10",
        "version": "2.0.6a",
        "kind": "curseforge-manifest",
        "project_id": 225550,
        "file_id": 3045516,
        "archive": "Agrarian-Skies-2-2.0.6a.zip",
        "api_url": "https://api.curseforge.com/v1",
        # Used when CURSEFORGE_API_KEY is missing or rejected. The website API
        # serves the same files as the download page without a key:
        # https://www.curseforge.com/minecraft/modpacks/agrarian-skies-2/download/3016703
        "fallback_version": "2.0.6",
        "fallback_file_id": 3016703,
        "fallback_archive": "Agrarian-Skies-2-2.0.6.zip",
        "site_api_url": "https://www.curseforge.com/api/v1",
    },
    "voltz": {
        "display": "Voltz",
        "minecraft": "1.4.7",
        "version": "1.1.4",
        "kind": "solder",
        "api_url": "https://solder.technicpack.net/api/modpack/voltz/1.1.4",
        "notes": [
            "Downloaded from Technic's Solder API (Voltz 1.1.4 for MC 1.4.7): includes ICBM, Atomic Science, Assembly Line, Electric Expansion, MFFS, and Mekanism.",
        ],
    },
}


def log(message: str) -> None:
    print(message, flush=True)


def sha1_file(path: Path) -> str:
    digest = hashlib.sha1()
    with path.open("rb") as handle:
        for chunk in iter(lambda: handle.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def md5_file(path: Path) -> str:
    digest = hashlib.md5()
    with path.open("rb") as handle:
        for chunk in iter(lambda: handle.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def sanitize_url(url: str) -> str:
    parts = urllib.parse.urlsplit(url)
    encoded_path = urllib.parse.quote(parts.path, safe="/:")
    return urllib.parse.urlunsplit((parts.scheme, parts.netloc, encoded_path, parts.query, parts.fragment))


def request_bytes(url: str, *, headers: dict[str, str] | None = None,
                  retries: int = 4) -> bytes:
    request_headers = {"User-Agent": USER_AGENT}
    if headers:
        request_headers.update(headers)
    req = urllib.request.Request(sanitize_url(url), headers=request_headers)
    last_error: Exception | None = None
    for attempt in range(retries):
        try:
            with urllib.request.urlopen(req, context=SSL_CONTEXT, timeout=120) as response:
                return response.read()
        except (urllib.error.URLError, TimeoutError, OSError) as exc:
            last_error = exc
            if attempt + 1 < retries:
                time.sleep(1.5 * (attempt + 1))
    raise RuntimeError(f"Download failed: {url}\n  {last_error}") from last_error


def download_file(
    url: str,
    destination: str | Path,
    force: bool = False,
    headers: dict[str, str] | None = None,
    expected_sha1: str | None = None,
    expected_md5: str | None = None,
) -> Path:
    destination = Path(destination)
    destination.parent.mkdir(parents=True, exist_ok=True)

    if destination.exists() and not force:
        if expected_sha1 and sha1_file(destination).lower() != expected_sha1.lower():
            print(f"  Cached file failed SHA-1; downloading again: {destination.name}")
        elif expected_md5 and md5_file(destination).lower() != expected_md5.lower():
            print(f"  Cached file failed MD5; downloading again: {destination.name}")
        else:
            print(f"  SKIP {destination} (already exists)")
            return destination

    print(f"  GET {url}")

    req_headers = {"User-Agent": "Mozilla/5.0"}
    if headers:
        req_headers.update(headers)

    request = urllib.request.Request(
        sanitize_url(url),
        headers=req_headers,
    )

    try:
        with urllib.request.urlopen(
            request,
            context=SSL_CONTEXT,
            timeout=120,
        ) as response:
            hasher = hashlib.sha1() if expected_sha1 else hashlib.md5() if expected_md5 else None
            with open(destination, "wb") as output:
                while chunk := response.read(1024 * 1024):
                    output.write(chunk)
                    if hasher:
                        hasher.update(chunk)

        expected = expected_sha1 or expected_md5
        if expected and hasher:
            actual = hasher.hexdigest()
            if actual.lower() != expected.lower():
                if destination.exists():
                    destination.unlink()
                kind = "SHA-1" if expected_sha1 else "MD5"
                raise RuntimeError(
                    f"{kind} mismatch for {destination.name}: expected {expected}, got {actual}"
                )

        print(f"  OK {destination}")
        return destination

    except Exception as exc:
        if destination.exists():
            destination.unlink()

        print(f"  ERROR: Download failed: {url}")
        print(f"  {exc}")
        raise


download = download_file


def json_request(url: str, *, headers: dict[str, str] | None = None) -> dict[str, Any]:
    raw = request_bytes(url, headers=headers)
    try:
        value = json.loads(raw)
    except json.JSONDecodeError as exc:
        raise RuntimeError(f"Expected JSON from {url}, received invalid JSON") from exc
    if not isinstance(value, dict):
        raise RuntimeError(f"Expected a JSON object from {url}")
    return value


def safe_relative_path(raw: str) -> Path:
    """Convert an archive/API path to a safe relative path."""
    posix = PurePosixPath(raw.replace("\\", "/"))
    if posix.is_absolute() or any(part in ("..", "") for part in posix.parts):
        raise RuntimeError(f"Unsafe archive path: {raw!r}")
    return Path(*posix.parts)


def is_mod_archive_path(name: str) -> bool:
    path = PurePosixPath(name.replace("\\", "/"))
    parts = {part.lower() for part in path.parts[:-1]}
    # 1.2.5-era Forge packs commonly shipped mods as .zip instead of .jar.
    return path.suffix.lower() in {".jar", ".zip"} and bool(parts.intersection({"mods", "coremods"}))


def normalize_mod_folder(name: str) -> Path:
    path = PurePosixPath(name.replace("\\", "/"))
    # Preserve mods/ versus coremods/, but do not recreate arbitrary archive paths.
    folder = "coremods" if "coremods" in {p.lower() for p in path.parts[:-1]} else "mods"
    return Path(folder) / Path(path.name)


def extract_mod_assets(jar_path: Path, assets_root: Path) -> int:
    """Extract embedded assets without unpacking code or other mod-archive contents.

    Per-JAR folders avoid collisions between mods that happen to ship the same
    asset namespace or file path.
    """
    extracted = 0
    mod_name = re.sub(r"[^A-Za-z0-9._-]+", "_", jar_path.stem)
    try:
        with zipfile.ZipFile(jar_path) as jar:
            for member in jar.infolist():
                if member.is_dir() or not member.filename.startswith("assets/"):
                    continue
                relative = safe_relative_path(member.filename)
                target = assets_root / "mod-assets" / mod_name / relative
                target.parent.mkdir(parents=True, exist_ok=True)
                with jar.open(member) as src, target.open("wb") as dst:
                    shutil.copyfileobj(src, dst)
                extracted += 1
    except zipfile.BadZipFile:
        log(f"  WARNING: not a readable JAR/ZIP, skipped assets: {jar_path.name}")
    return extracted


def count_art(jar_path: Path) -> int:
    """Textures and sounds anywhere in the archive (1.2.5 mods keep them at the root, not in assets/)."""
    try:
        with zipfile.ZipFile(jar_path) as jar:
            return sum(n.lower().endswith((".png", ".ogg", ".wav")) for n in jar.namelist())
    except zipfile.BadZipFile:
        return 0


def register_jar(jar_path: Path, assets_root: Path, records: list[dict[str, Any]]) -> None:
    count = extract_mod_assets(jar_path, assets_root)
    records.append({
        "archive": str(jar_path.relative_to(assets_root)),
        "sha1": sha1_file(jar_path),
        "embedded_asset_files": count,
        "art_files": count_art(jar_path),
    })


def harvest_modpack_zip(archive: Path, pack_root: Path, *, force: bool = False) -> list[dict[str, Any]]:
    mods_root = pack_root / "mods"
    mods_root.mkdir(parents=True, exist_ok=True)
    records: list[dict[str, Any]] = []
    seen: set[str] = set()
    with zipfile.ZipFile(archive) as zf:
        for member in zf.infolist():
            if member.is_dir():
                continue
            normalized = member.filename.replace("\\", "/")
            low = normalized.lower()

            if is_mod_archive_path(normalized):
                relative = normalize_mod_folder(normalized)
                target = pack_root / relative
                if target.name.lower() in seen and not force:
                    log(f"  WARNING: duplicate mod filename, keeping first: {target.name}")
                    continue
                seen.add(target.name.lower())
                target.parent.mkdir(parents=True, exist_ok=True)
                if not target.exists() or force:
                    with zf.open(member) as src, target.open("wb") as dst:
                        shutil.copyfileobj(src, dst)
                register_jar(target, pack_root, records)

            # Keep pack-provided assets separate from assets embedded in mod JARs.
            marker = "/overrides/assets/"
            if marker in f"/{low}":
                # Find the path after the overrides directory; preserve the assets/ prefix.
                parts = PurePosixPath(normalized).parts
                try:
                    overrides_index = next(i for i, part in enumerate(parts) if part.lower() == "overrides")
                    relative_parts = parts[overrides_index + 1:]
                    if relative_parts and relative_parts[0].lower() == "assets":
                        relative = safe_relative_path("/".join(relative_parts))
                        dest = pack_root / "pack-assets" / relative
                        dest.parent.mkdir(parents=True, exist_ok=True)
                        if not dest.exists() or force:
                            with zf.open(member) as src, dest.open("wb") as dst:
                                shutil.copyfileobj(src, dst)
                except StopIteration:
                    pass
    return records


def fetch_tekkit(pack_root: Path, cache_root: Path, force: bool) -> list[dict[str, Any]]:
    spec = PACKS["tekkit"]
    archive = cache_root / spec["archive"]
    download(spec["url"], archive, force=force)
    log(f"Extracting {spec['display']} {spec['version']} mod JARs/assets...")
    records = harvest_modpack_zip(archive, pack_root, force=force)
    return records + fetch_tekkit_client(pack_root, cache_root, force)


def fetch_tekkit_client(pack_root: Path, cache_root: Path, force: bool) -> list[dict[str, Any]]:
    """The client build: each Solder mod zip, unpacked as the launcher would into client/."""
    spec = PACKS["tekkit"]
    build = json_request(spec["client_api_url"])
    (cache_root / f"tekkit-{spec['version']}-solder.json").write_text(json.dumps(build, indent=2), encoding="utf-8")
    mods = build.get("mods")
    if not isinstance(mods, list) or not mods:
        raise RuntimeError("Solder did not list any mods for the Tekkit client build")
    log(f"Downloading the {spec['display']} {spec['version']} client build ({len(mods)} zips)...")
    client_root = pack_root / "client"
    records: list[dict[str, Any]] = []
    for mod in mods:
        url = mod.get("url")
        if not isinstance(url, str) or not url.startswith("https://"):
            log(f"  WARNING: no download URL for {mod.get('name')}; skipped")
            continue
        md5 = mod.get("md5") if isinstance(mod.get("md5"), str) else None
        archive = download(url, cache_root / "tekkit-client" / Path(urllib.parse.urlsplit(url).path).name,
                           force=force, expected_md5=md5)
        with zipfile.ZipFile(archive) as zf:
            for member in zf.infolist():
                if member.is_dir():
                    continue
                target = client_root / safe_relative_path(member.filename)
                target.parent.mkdir(parents=True, exist_ok=True)
                if not target.exists() or force:
                    with zf.open(member) as src, target.open("wb") as dst:
                        shutil.copyfileobj(src, dst)
                if target.suffix.lower() in {".jar", ".zip"}:
                    register_jar(target, pack_root, records)
                    records[-1]["side"] = "client"
    # Some mods (ComputerCraft, ccSensors, Weapon Mod...) ship unpacked as a folder under mods/.
    for folder in sorted(p for p in (client_root / "mods").iterdir() if p.is_dir()):
        files = [f for f in folder.rglob("*") if f.is_file()]
        if any(f.suffix == ".class" for f in files):
            records.append({
                "archive": str(folder.relative_to(pack_root)),
                "unpacked": True,
                "embedded_asset_files": 0,
                "art_files": sum(f.suffix.lower() in {".png", ".ogg", ".wav"} for f in files),
                "side": "client",
            })
    return records


def fetch_direwolf20(pack_root: Path, cache_root: Path, force: bool) -> list[dict[str, Any]]:
    spec = PACKS["direwolf20"]
    manifest_path = cache_root / "direwolf20-5.3.2-manifest.json"
    manifest = json_request(spec["api_url"])
    manifest_path.parent.mkdir(parents=True, exist_ok=True)
    manifest_path.write_text(json.dumps(manifest, indent=2), encoding="utf-8")
    files = manifest.get("files")
    if not isinstance(files, list):
        raise RuntimeError("FTB API response did not contain a 'files' array")

    records: list[dict[str, Any]] = []
    downloaded = 0
    for entry in files:
        if not isinstance(entry, dict):
            continue
        path = str(entry.get("path", ""))
        name = str(entry.get("name", ""))
        kind = str(entry.get("type", "")).lower()
        combined = f"{path.rstrip('/')}/{name}" if name else path
        is_mod = kind == "mod" or is_mod_archive_path(combined)
        if not is_mod or PurePosixPath(combined).suffix.lower() not in {".jar", ".zip"}:
            continue

        url = entry.get("url")
        if not isinstance(url, str) or not url.startswith("https://"):
            mirrors = entry.get("mirrors") or []
            url = next((m for m in mirrors if isinstance(m, str) and m.startswith("https://")), None)
        if not url:
            log(f"  WARNING: no download URL for {name or combined}; skipped")
            continue

        relative = normalize_mod_folder(combined)
        target = pack_root / relative
        expected_sha1 = entry.get("sha1") if isinstance(entry.get("sha1"), str) else None
        download(url, target, force=force, expected_sha1=expected_sha1)
        register_jar(target, pack_root, records)
        downloaded += 1

    if downloaded == 0:
        raise RuntimeError("No mod JARs were found in the Direwolf20 FTB manifest")
    return records


def curseforge_headers(api_key: str) -> dict[str, str]:
    return {"x-api-key": api_key, "Accept": "application/json"}


def curseforge_download_url(api_base: str, project_id: int, file_id: int,
                            api_key: str) -> str:
    endpoint = f"{api_base}/mods/{project_id}/files/{file_id}/download-url"
    response = json_request(endpoint, headers=curseforge_headers(api_key))
    url = response.get("data")
    if not isinstance(url, str) or not url.startswith("https://"):
        raise RuntimeError(f"CurseForge did not return a downloadable URL for {project_id}/{file_id}")
    return url


def download_curseforge_file(api_base: str, project_id: int, file_id: int,
                             destination: Path, api_key: str, force: bool) -> Path:
    if destination.exists() and not force:
        return destination
    url = curseforge_download_url(api_base, project_id, file_id, api_key)
    # CurseForge's CDN download authentication uses the same key header.
    headers = {"x-api-key": api_key, "User-Agent": USER_AGENT}
    return download(url, destination, headers=headers, force=force)


def curseforge_site_file_name(site_base: str, project_id: int, file_id: int) -> str:
    response = json_request(f"{site_base}/mods/{project_id}/files/{file_id}")
    data = response.get("data")
    name = data.get("fileName") if isinstance(data, dict) else None
    if not isinstance(name, str) or not name:
        raise RuntimeError(f"CurseForge site API returned no file name for {project_id}/{file_id}")
    return name


def harvest_curseforge_pack(archive: Path, pack_root: Path, force: bool, resolve) -> list[dict[str, Any]]:
    """Extract pack asset overrides and download every required manifest mod.

    resolve(project_id, file_id) returns (url, filename, headers) for one file.
    """
    with zipfile.ZipFile(archive) as zf:
        try:
            manifest = json.loads(zf.read("manifest.json"))
        except KeyError as exc:
            raise RuntimeError("Agrarian Skies archive did not contain manifest.json") from exc

        files = manifest.get("files")
        if not isinstance(files, list):
            raise RuntimeError("Agrarian Skies manifest did not contain a files array")

        # Extract only pack asset overrides, not configs, worlds, scripts, or other files.
        overrides = str(manifest.get("overrides", "overrides"))
        for member in zf.infolist():
            if member.is_dir():
                continue
            parts = PurePosixPath(member.filename.replace("\\", "/")).parts
            try:
                index = next(i for i, part in enumerate(parts) if part == overrides)
            except StopIteration:
                continue
            relative_parts = parts[index + 1:]
            if not relative_parts or relative_parts[0].lower() != "assets":
                continue
            relative = safe_relative_path("/".join(relative_parts))
            target = pack_root / "pack-assets" / relative
            target.parent.mkdir(parents=True, exist_ok=True)
            if not target.exists() or force:
                with zf.open(member) as src, target.open("wb") as dst:
                    shutil.copyfileobj(src, dst)

    mods_root = pack_root / "mods"
    mods_root.mkdir(parents=True, exist_ok=True)
    records: list[dict[str, Any]] = []
    total = len(files)
    for index, item in enumerate(files, start=1):
        if not isinstance(item, dict):
            continue
        if item.get("required", True) is False:
            continue
        project_id = item.get("projectID")
        file_id = item.get("fileID")
        if not isinstance(project_id, int) or not isinstance(file_id, int):
            log(f"  WARNING: malformed CurseForge manifest item: {item}")
            continue
        url, filename, headers = resolve(project_id, file_id)
        if not filename or "." not in filename:
            filename = f"curseforge-{project_id}-{file_id}.jar"
        target = mods_root / safe_relative_path(filename).name
        log(f"  [{index}/{total}] {target.name}")
        download(url, target, headers=headers, force=force)
        # CurseForge manifests may include non-JAR files, but modpack mod files are JARs.
        if target.suffix.lower() in {".jar", ".zip"}:
            register_jar(target, pack_root, records)
    return records


def fetch_agrarian_with_key(pack_root: Path, cache_root: Path, force: bool,
                            api_key: str) -> list[dict[str, Any]]:
    spec = PACKS["agrarian"]
    archive = cache_root / spec["archive"]
    download_curseforge_file(
        spec["api_url"], spec["project_id"], spec["file_id"], archive, api_key, force
    )

    def resolve(project_id: int, file_id: int):
        url = curseforge_download_url(spec["api_url"], project_id, file_id, api_key)
        filename = urllib.parse.unquote(PurePosixPath(urllib.parse.urlparse(url).path).name)
        return url, filename, {"x-api-key": api_key}

    return harvest_curseforge_pack(archive, pack_root, force, resolve)


def fetch_agrarian_without_key(pack_root: Path, cache_root: Path, force: bool) -> list[dict[str, Any]]:
    spec = PACKS["agrarian"]
    site = spec["site_api_url"]
    archive = cache_root / spec["fallback_archive"]
    pack_url = f"{site}/mods/{spec['project_id']}/files/{spec['fallback_file_id']}/download"
    download(pack_url, archive, force=force)

    def resolve(project_id: int, file_id: int):
        url = f"{site}/mods/{project_id}/files/{file_id}/download"
        return url, curseforge_site_file_name(site, project_id, file_id), None

    return harvest_curseforge_pack(archive, pack_root, force, resolve)


def fetch_agrarian(pack_root: Path, cache_root: Path, force: bool) -> tuple[list[dict[str, Any]], str]:
    """Return the collected mod records and the pack version actually fetched."""
    spec = PACKS["agrarian"]
    api_key = os.environ.get("CURSEFORGE_API_KEY", "").strip()
    if api_key:
        try:
            return fetch_agrarian_with_key(pack_root, cache_root, force, api_key), spec["version"]
        except Exception as exc:
            log(f"  WARNING: CurseForge API key not working ({exc}).")
    else:
        log("  NOTE: CURSEFORGE_API_KEY not configured.")

    log(f"  Falling back to the public CurseForge download for {spec['display']} "
        f"{spec['fallback_version']} (file {spec['fallback_file_id']}).")
    return fetch_agrarian_without_key(pack_root, cache_root, force), spec["fallback_version"]


def fetch_voltz(pack_root: Path, cache_root: Path, force: bool) -> list[dict[str, Any]]:
    """Fetch Voltz mod archives from Technic's Solder API (ICBM, Atomic Science, Assembly Line, Electric Expansion, MFFS, Mekanism)."""
    spec = PACKS["voltz"]
    build = json_request(spec["api_url"])
    cache_root.mkdir(parents=True, exist_ok=True)
    (cache_root / f"voltz-{spec['version']}-solder.json").write_text(json.dumps(build, indent=2), encoding="utf-8")
    mods = build.get("mods")
    if not isinstance(mods, list) or not mods:
        raise RuntimeError("Solder did not list any mods for Voltz")
    log(f"Downloading {spec['display']} {spec['version']} ({len(mods)} zips)...")
    records: list[dict[str, Any]] = []
    for mod in mods:
        url = mod.get("url")
        if not isinstance(url, str) or not url.startswith("https://"):
            log(f"  WARNING: no download URL for {mod.get('name')}; skipped")
            continue
        md5 = mod.get("md5") if isinstance(mod.get("md5"), str) else None
        archive = download(
            url,
            cache_root / "voltz" / Path(urllib.parse.urlsplit(url).path).name,
            force=force,
            expected_md5=md5,
        )
        with zipfile.ZipFile(archive) as zf:
            for member in zf.infolist():
                if member.is_dir():
                    continue
                rel = safe_relative_path(member.filename)
                if not is_mod_archive_path(rel.as_posix()) or rel.suffix.lower() not in {".jar", ".zip"}:
                    continue
                target = pack_root / normalize_mod_folder(rel.as_posix())
                target.parent.mkdir(parents=True, exist_ok=True)
                if not target.exists() or force:
                    with zf.open(member) as src, target.open("wb") as dst:
                        shutil.copyfileobj(src, dst)
                register_jar(target, pack_root, records)
                records[-1]["side"] = "client"
    return records


def write_metadata(pack_key: str, pack_root: Path, records: list[dict[str, Any]],
                   pack_version: str | None = None) -> None:
    spec = PACKS[pack_key]
    payload = {
        "pack": spec["display"],
        "minecraft_version": spec["minecraft"],
        "pack_version": pack_version or spec["version"],
        "mod_jars": len(records),
        "client_mods": sum(r.get("side") == "client" for r in records),
        "embedded_asset_files": sum(r["embedded_asset_files"] for r in records),
        "art_files": sum(r["art_files"] for r in records),
        "mods": records,
        "notes": [
            "Only mod/coremod JARs and their embedded assets are collected.",
            "Mod archive assets are preserved per archive under mod-assets/<archive-name>/assets/ to avoid collisions.",
            "Pack-provided assets are stored under pack-assets/assets/.",
            "Minecraft's vanilla asset index/object files are not included.",
            *spec.get("notes", []),
        ],
    }
    pack_root.mkdir(parents=True, exist_ok=True)
    (pack_root / "pack-info.json").write_text(json.dumps(payload, indent=2), encoding="utf-8")


def run_pack(pack_key: str, output: Path, cache: Path, force: bool) -> None:
    pack_root = output / pack_key
    pack_root.mkdir(parents=True, exist_ok=True)
    log(f"\n== {PACKS[pack_key]['display']} ({PACKS[pack_key]['minecraft']}, {PACKS[pack_key]['version']}) ==")

    pack_version = None
    if pack_key == "tekkit":
        records = fetch_tekkit(pack_root, cache, force)
    elif pack_key == "direwolf20":
        records = fetch_direwolf20(pack_root, cache, force)
    elif pack_key == "agrarian":
        records, pack_version = fetch_agrarian(pack_root, cache, force)
    elif pack_key == "voltz":
        records = fetch_voltz(pack_root, cache, force)
    else:
        raise ValueError(pack_key)

    write_metadata(pack_key, pack_root, records, pack_version)
    log(
        f"Done: {len(records)} JARs; "
        f"{sum(r['embedded_asset_files'] for r in records)} embedded asset files, "
        f"{sum(r['art_files'] for r in records)} textures/sounds in all -> {pack_root}"
    )


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("pack", choices=["tekkit", "direwolf20", "agrarian", "voltz", "list"])
    parser.add_argument("--output", type=Path, default=Path("./assets"))
    parser.add_argument("--cache", type=Path, default=Path("./.cache/modpacks"))
    parser.add_argument("--force", action="store_true", help="redownload cached source files")
    args = parser.parse_args()

    if args.pack == "list":
        for key, spec in PACKS.items():
            print(f"{key:12} {spec['display']} | Minecraft {spec['minecraft']} | pack {spec['version']}")
        return 0

    try:
        run_pack(args.pack, args.output.resolve(), args.cache.resolve(), args.force)
    except Exception as exc:
        print(f"ERROR: {exc}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
