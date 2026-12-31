<<<<<<< HEAD
#!/usr/bin/env python3
"""
Validate and package Rekkit mods into Horizon's Dual-Artifact formats:
  1. Content Mod (.hmod): data/ and assets/ with horizon-mod.toml (API 0.2, registries).
  2. Native Mod (.hnmod): horizon-native.json + mixins/<id>/ source bundle (NATIVE_HOOKS_API).

Implements the exact validation rules of:
  - horizon/crates/horizon-mods/src/manifest.rs
  - horizon/crates/horizon-mods/src/content.rs
  - horizon/crates/horizon-mods/src/index/native.rs
  - horizon/crates/horizon-mods/src/index/registry.rs
"""

from __future__ import annotations

import argparse
import hashlib
import json
import re
import subprocess
import sys
import tomllib
import zipfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import atlas_sprites  # noqa: E402
import checkout  # noqa: E402
import contract_check  # noqa: E402
import package_hooks  # noqa: E402

import os, sys
_ROOT = Path(__file__).resolve().parents[1]

def _target_root() -> Path:
    """target/ on the connected external drive (macOS: a real mount under /Volumes, not the boot
    volume's symlink), else ROOT/target. REKKIT_TARGET_DIR overrides."""
    if os.environ.get("REKKIT_TARGET_DIR"):
        return Path(os.environ["REKKIT_TARGET_DIR"]).resolve()
    if sys.platform == "darwin":
        vols = Path("/Volumes")
        try:
            for v in sorted(vols.iterdir()):
                if not v.is_symlink() and os.path.ismount(v) and os.access(v, os.W_OK):
                    return v / "rekkit-target"
        except OSError:
            pass
    return _ROOT / "target"


TARGET_ROOT = _target_root()

ID_RE = re.compile(r"^[a-z0-9_]{1,64}$")
NS_RE = re.compile(r"^[a-z0-9_.-]{1,64}$")
PATH_PART_RE = re.compile(r"^[a-z0-9_.-]+$")
VANILLA_ID_RE = re.compile(r"^minecraft:[a-z0-9_./-]+$")
HEX40_RE = re.compile(r"^[0-9a-f]{40}$")
RESERVED_NAMESPACES = {"minecraft", "c", "horizon"}

MANIFEST_KEYS = {
    "id",
    "name",
    "version",
    "description",
    "authors",
    "api",
    "side",
    "capabilities",
    "namespaces",
    "experimental",
}
NATIVE_JSON_KEYS = {"schema", "id", "version", "game", "horizon", "mixins", "hooks"}
REGISTRY_TOML_KEYS = {"name", "summary", "description", "authors", "license"}
BLOCK_FILE_KEYS = {"template", "properties", "shapes", "collision_shapes", "default_state", "state_properties", "connects_to", "thickness", "wood_type", "wall_block", "item", "components",
                   "shapes_from_block_entity", "state_light"}
BLOCK_PROP_KEYS = {
    "hardness",
    "explosion_resistance",
    "light",
    "requires_tool",
    "random_ticks",
    "dynamic_light",
    "friction",
    "map_color",
    "sounds",
    # The rest of BlockProperties in the pinned engine (crates/horizon-mod-package/src/content.rs).
    "destroy_overlay",
    "ignited_by_lava",
    "instrument",
    "occludes",
    "push_reaction",
    "redstone_conductor",
    "render_shape",
    "replaceable",
    "skip_same_block_faces",
}
# Vanilla's NoteBlockInstrument constants, as Horizon's content.rs names them.
NOTE_INSTRUMENTS = set((
    "HARP BASEDRUM SNARE HAT BASS FLUTE BELL GUITAR CHIME XYLOPHONE IRON_XYLOPHONE "
    "COW_BELL DIDGERIDOO BIT BANJO PLING TRUMPET TRUMPET_EXPOSED TRUMPET_OXIDIZED "
    "TRUMPET_WEATHERED ZOMBIE SKELETON CREEPER DRAGON WITHER_SKELETON PIGLIN CUSTOM_HEAD "
).split())
ITEM_FILE_KEYS = {"template", "max_stack_size", "rarity", "crafting_remainder", "components"}
RESOURCE_ID = re.compile(r"[a-z0-9_.-]+:[a-z0-9_./-]+")
ENTITY_TYPE_KEYS = {"template", "shadow_radius", "shadow_strength", "item", "damage", "attributes",
                    "passenger_attachments", "sounds", "width", "height", "allowed_in_peaceful", "baby",
                    "experience_multiplier"}
MOB_EFFECT_KEYS = {"category", "color", "sort_order", "attribute_modifiers"}  # Horizon's reader checks their contents
CREATIVE_TAB_KEYS = {"title", "icon", "items", "before", "after"}
# Content mods' own creative tabs (data/<id>/horizon/creative_tab/) arrived in this Horizon commit.
CREATIVE_TABS_SINCE = "74ff545e60fbda2377255effa9c52fc0c346ec5d"
HORIZON_GIT = checkout.shared("horizon")
EFFECT_CATEGORIES = {"beneficial", "harmful", "neutral"}
RARITIES = {"common", "uncommon", "rare", "epic"}
ITEM_ID_RE = re.compile(r"^[a-z0-9_.-]+:[a-z0-9_./-]+$")


# Keys horizon-mixins accepts in horizon-mixin.toml (horizon-mixins-core/src/manifest.rs, rev 3f99a5c).
MIXIN_TOP_KEYS = {"mod", "compatibility", "injection", "bridge", "module", "state"}
MIXIN_MOD_KEYS = {"id", "version", "priority"}


class ValidationError(Exception):
    pass


def check_content_path(rel_path: str) -> None:
    parts = rel_path.split("/")
    if len(parts) < 3 or parts[0] not in ("assets", "data"):
        raise ValidationError(f"{rel_path!r} is not a plain assets/ or data/ path")
    for part in parts[1:]:
        if not part or part in (".", "..") or not PATH_PART_RE.match(part):
            raise ValidationError(f"{rel_path!r} contains invalid resource path segment {part!r}")


def validate_components(rel_path: str, components: object, allow_stack_and_rarity: bool) -> None:
    if not isinstance(components, dict):
        raise ValidationError(f"{rel_path}: components must be a JSON object")
    for k, v in components.items():
        removed = k.startswith("!")
        kind = k[1:] if removed else k
        if not VANILLA_ID_RE.match(kind):
            raise ValidationError(f"{rel_path}: component {k!r} is not a vanilla type (minecraft:...)")
        short = kind.removeprefix("minecraft:")
        if not allow_stack_and_rarity and short in ("max_stack_size", "rarity"):
            raise ValidationError(f"{rel_path}: component {k!r}: set {short} on the item directly")
        if removed:
            if v != {}:
                raise ValidationError(f"{rel_path}: removal component {k!r} must have value {{}}")
            continue
        if short == "max_stack_size":
            if not isinstance(v, int) or isinstance(v, bool) or not (1 <= v <= 99):
                raise ValidationError(f"{rel_path}: component {k!r} must be 1..99")
        elif short == "rarity":
            if not isinstance(v, str) or v not in RARITIES:
                raise ValidationError(f"{rel_path}: component {k!r} must be one of {sorted(RARITIES)}")


def validate_block_json(rel_path: str, data: dict) -> bool:
    unknown = set(data.keys()) - BLOCK_FILE_KEYS
    if unknown:
        raise ValidationError(f"{rel_path}: unknown keys {sorted(unknown)}")
    light = data.get("state_light")
    if light is not None:
        levels = [*light.get("values", {}).values(), light.get("default", 0)]
        if any(type(level) is not int or not 0 <= level <= 15 for level in levels):
            raise ValidationError(f"{rel_path}: state_light values are integers 0 to 15")
    template = data.get("template", "")
    if not isinstance(template, str) or not VANILLA_ID_RE.match(template):
        raise ValidationError(f"{rel_path}: template {template!r} is not a vanilla block (minecraft:...)")
    props = data.get("properties", {})
    if not isinstance(props, dict):
        raise ValidationError(f"{rel_path}: properties must be a JSON object")
    unknown_props = set(props.keys()) - BLOCK_PROP_KEYS
    if unknown_props:
        raise ValidationError(f"{rel_path}: unknown block properties {sorted(unknown_props)}")
    if "hardness" in props and props["hardness"] < 0 and props["hardness"] != -1:
        raise ValidationError(f"{rel_path}: hardness must be >= 0 or -1")
    if "light" in props and not (0 <= int(props["light"]) <= 15):
        raise ValidationError(f"{rel_path}: light must be 0..15")
    if "sounds" in props and not VANILLA_ID_RE.match(str(props["sounds"])):
        raise ValidationError(f"{rel_path}: sounds must name a vanilla block (minecraft:...)")
    if "instrument" in props and props["instrument"] not in NOTE_INSTRUMENTS:
        raise ValidationError(f"{rel_path}: instrument must be a NoteBlockInstrument name (BASEDRUM), not {props['instrument']!r}")
    has_item = bool(data.get("item", True))
    components = data.get("components", {})
    if components and not has_item:
        raise ValidationError(f"{rel_path}: components requires item = true")
    validate_components(rel_path, components, allow_stack_and_rarity=True)
    if not all(isinstance(v, str) for v in data.get("default_state", {}).values()):
        raise ValidationError(f"{rel_path}: default_state values must be strings (\"false\", not false)")
    sp = data.get("state_properties", {})
    if sp and not isinstance(sp, dict):
        raise ValidationError(f"{rel_path}: state_properties must be an object")
    for name, prop in sp.items():
        if not isinstance(name, str) or not re.match(r"^[a-z0-9_]+$", name):
            raise ValidationError(f"{rel_path}: state property name {name!r} is invalid")
        if not isinstance(prop, dict) or set(prop.keys()) - {"type", "values"}:
            raise ValidationError(f"{rel_path}: state property {name!r} must have type and optional values")
        if prop.get("type") == "boolean":
            continue
        elif prop.get("type") == "enum":
            values = prop.get("values", [])
            if not values or not all(isinstance(v, str) and re.match(r"^[a-z0-9_]+$", v) for v in values):
                raise ValidationError(f"{rel_path}: state property {name!r} enum values must be non-empty list of valid names")
        else:
            raise ValidationError(f"{rel_path}: state property {name!r} unknown type {prop.get('type')!r}")
    return has_item


def validate_item_json(rel_path: str, data: dict) -> str | None:
    unknown = set(data.keys()) - ITEM_FILE_KEYS
    if unknown:
        raise ValidationError(f"{rel_path}: unknown keys {sorted(unknown)}")
    template = data.get("template", "")
    if not isinstance(template, str) or not VANILLA_ID_RE.match(template):
        raise ValidationError(f"{rel_path}: template {template!r} is not a vanilla item (minecraft:...)")
    if "max_stack_size" in data:
        ms = data["max_stack_size"]
        if not isinstance(ms, int) or isinstance(ms, bool) or not (1 <= ms <= 99):
            raise ValidationError(f"{rel_path}: max_stack_size must be 1..99")
    if "rarity" in data and data["rarity"] not in RARITIES:
        raise ValidationError(f"{rel_path}: rarity must be one of {sorted(RARITIES)}")
    remainder = data.get("crafting_remainder")
    if remainder is not None:
        if not isinstance(remainder, str) or not ITEM_ID_RE.match(remainder):
            raise ValidationError(f"{rel_path}: crafting_remainder {remainder!r} is not a valid item id")
        if remainder == "minecraft:air":
            raise ValidationError(f"{rel_path}: crafting_remainder cannot be minecraft:air")
    validate_components(rel_path, data.get("components", {}), allow_stack_and_rarity=False)
    return remainder


def horizon_has(commit: str, pin: str | None) -> bool | None:
    """Whether Horizon at `pin` (or the checked-out horizon submodule HEAD when unpinned) includes `commit`."""
    if not (HORIZON_GIT / ".git").exists():
        return None
    target = pin or "HEAD"
    r = subprocess.run(["git", "merge-base", "--is-ancestor", commit, target], cwd=HORIZON_GIT, capture_output=True)
    if r.returncode == 1:  # a shallow clone's history is cut off: "not an ancestor" there is not known, not false
        shallow = subprocess.run(["git", "rev-parse", "--is-shallow-repository"], cwd=HORIZON_GIT,
                                 capture_output=True, text=True)
        if shallow.stdout.strip() == "true":
            return None
    return {0: True, 1: False}.get(r.returncode)


def validate_creative_tab_json(rel_path: str, data: dict) -> list[str]:
    """A creative tab as Horizon reads it (CreativeTabFile in horizon-mod-package/src/content.rs): title, icon
    and items, each an item id or a stack `{"id", "components"}`, and before/after. Returns its items' ids."""
    unknown = set(data.keys()) - CREATIVE_TAB_KEYS
    if unknown:
        raise ValidationError(f"{rel_path}: unknown keys {sorted(unknown)} (a tab has title, icon, items, before, after)")
    if not isinstance(data.get("title"), str) or not data["title"]:
        raise ValidationError(f"{rel_path}: title must be text or a lang key")
    items = data.get("items")
    if not tab_stack_ok(data.get("icon")):
        raise ValidationError(f"{rel_path}: icon must be an item id (namespace:path) or {{id, components}}")
    if not isinstance(items, list) or not items or not all(map(tab_stack_ok, items)):
        raise ValidationError(f"{rel_path}: items must be a non-empty list of item ids (namespace:path) or "
                              "{id, components}")
    for field in ("before", "after"):
        anchor = data.get(field)
        if anchor is not None and (not isinstance(anchor, str) or not ITEM_ID_RE.match(anchor)
                                   or anchor.startswith("minecraft:")):
            raise ValidationError(f"{rel_path}: {field} must name a custom tab (namespace:path)")
    return [contract_check.tab_item(i) for i in items]


def tab_stack_ok(entry: object) -> bool:
    if isinstance(entry, dict):
        return (set(entry) <= {"id", "components"} and isinstance(entry.get("id"), str)
                and bool(ITEM_ID_RE.match(entry["id"])) and isinstance(entry.get("components", {}), dict))
    return isinstance(entry, str) and bool(ITEM_ID_RE.match(entry))


def validate_mob_effect_json(rel_path: str, data: dict) -> None:
    unknown = set(data.keys()) - MOB_EFFECT_KEYS
    if unknown:
        raise ValidationError(f"{rel_path}: unknown keys {sorted(unknown)}")
    category = data.get("category")
    if category not in EFFECT_CATEGORIES:
        raise ValidationError(f"{rel_path}: category must be one of {sorted(EFFECT_CATEGORIES)}")
    color = data.get("color")
    if not isinstance(color, int) or isinstance(color, bool) or not (0 <= color <= 0xFF_FFFF):
        raise ValidationError(f"{rel_path}: color must be 0..=16777215 (0xFFFFFF)")


def validate_entity_type_json(rel_path: str, data: dict) -> None:
    """The rules of Horizon's reader (horizon-mod-package, content/entity_type.rs), so a typo fails here."""
    unknown = set(data) - ENTITY_TYPE_KEYS
    if unknown:
        raise ValidationError(f"{rel_path}: unknown keys {sorted(unknown)}")
    if not isinstance(data.get("template"), str) or not RESOURCE_ID.fullmatch(data["template"]):
        raise ValidationError(f"{rel_path}: \"template\" names the vanilla entity it is made from")
    if ("width" in data) != ("height" in data):
        raise ValidationError(f"{rel_path}: width and height are given together")
    attributes = data.get("attributes", {})
    if not isinstance(attributes, dict) or any(
            not RESOURCE_ID.fullmatch(k) or type(v) not in (int, float) for k, v in attributes.items()):
        raise ValidationError(f"{rel_path}: attributes maps attribute ids to numbers")


def validate_content_dir(mod_id: str, content_dir: Path,
                         horizon_pin: str | None = None) -> tuple[str, dict, list[tuple[str, bytes]]]:
    if (content_dir / "Cargo.toml").exists():
        raise ValidationError(
            f"{content_dir}/Cargo.toml exists: cargo-horizon-mod refuses folders with Cargo.toml (code is native)"
        )
    if (content_dir / "mod.wasm").exists():
        raise ValidationError(f"{content_dir}/mod.wasm exists: WebAssembly mod runtime is removed in Horizon")

    manifest_path = content_dir / "horizon-mod.toml"
    if not manifest_path.is_file():
        raise ValidationError(f"missing {manifest_path}")
    manifest_text = manifest_path.read_text(encoding="utf-8")
    manifest = tomllib.loads(manifest_text)

    unknown = set(manifest.keys()) - MANIFEST_KEYS
    if unknown:
        raise ValidationError(f"{manifest_path}: unknown keys {sorted(unknown)}")
    if manifest.get("id") != mod_id or not ID_RE.match(mod_id):
        raise ValidationError(f"{manifest_path}: id {manifest.get('id')!r} must match mod directory {mod_id!r}")
    if manifest.get("api") != "0.2":
        raise ValidationError(f"{manifest_path}: content mods must set api = '0.2'")
    if manifest.get("side", "client") not in ("both", "client"):
        raise ValidationError(f"{manifest_path}: content mod side must be 'both' or 'client'")
    caps = manifest.get("capabilities", [])
    if "registries" not in caps:
        raise ValidationError(f"{manifest_path}: content mod must include 'registries' in capabilities")

    extra_ns = manifest.get("namespaces", [])
    seen_ns: set[str] = set()
    for ns in extra_ns:
        if not NS_RE.match(ns):
            raise ValidationError(f"{manifest_path}: invalid namespace {ns!r}")
        if ns in RESERVED_NAMESPACES:
            raise ValidationError(f"{manifest_path}: reserved namespace {ns!r} cannot be claimed")
        if ns == mod_id or ns in seen_ns:
            raise ValidationError(f"{manifest_path}: duplicate namespace {ns!r}")
        seen_ns.add(ns)

    owned_ns = {mod_id, *extra_ns}
    files: list[tuple[str, bytes]] = []
    for top in ("assets", "data"):
        top_dir = content_dir / top
        if not top_dir.exists():
            continue
        for p in sorted(top_dir.rglob("*")):
            if p.is_symlink():
                raise ValidationError(f"{p}: symlinks are not allowed in content mods")
            if p.is_file():
                rel = p.relative_to(content_dir).as_posix()
                check_content_path(rel)
                files.append((rel, p.read_bytes()))

    files.sort(key=lambda item: item[0])
    declared_ids: set[str] = set()
    declared_effects: set[str] = set()
    remainders: list[tuple[str, str]] = []
    tab_items: list[tuple[str, str]] = []

    for rel, raw in files:
        parts = rel.split("/", 2)
        top, ns, rest = parts[0], parts[1], parts[2]
        allowed = (ns in owned_ns) or (top == "data" and ns in ("minecraft", "c") and rest.startswith("tags/"))
        # Horizon appends a mod's atlas sources to vanilla's own (docs/modding, content-mods.md).
        allowed = allowed or (top == "assets" and ns == "minecraft" and re.fullmatch(r"atlases/[a-z0-9_]+\.json", rest))
        if not allowed:
            raise ValidationError(f"{rel}: file outside owned namespaces {sorted(owned_ns)}, shared tags and minecraft's atlases")
        if ns != mod_id and top == "data" and rest.startswith("horizon/"):
            raise ValidationError(f"{rel}: blocks/items/mob_effects must be declared under data/{mod_id}/horizon/")
        if ns == mod_id and top == "data" and rest.startswith("horizon/"):
            sub = rest.removeprefix("horizon/")
            if sub.startswith("block/") and sub.endswith(".json"):
                name = sub.removeprefix("block/").removesuffix(".json")
                if "/" in name:
                    raise ValidationError(f"{rel}: nested block declarations are not allowed")
                block_id = f"{mod_id}:{name}"
                has_item = validate_block_json(rel, json.loads(raw.decode("utf-8")))
                if has_item:
                    declared_ids.add(block_id)
            elif sub.startswith("item/") and sub.endswith(".json"):
                name = sub.removeprefix("item/").removesuffix(".json")
                if "/" in name:
                    raise ValidationError(f"{rel}: nested item declarations are not allowed")
                item_id = f"{mod_id}:{name}"
                remainder = validate_item_json(rel, json.loads(raw.decode("utf-8")))
                if item_id in declared_ids:
                    raise ValidationError(f"{rel}: {item_id} collides with a block item")
                declared_ids.add(item_id)
                if remainder is not None:
                    remainders.append((rel, remainder))
            elif sub.startswith("mob_effect/") and sub.endswith(".json"):
                name = sub.removeprefix("mob_effect/").removesuffix(".json")
                if "/" in name:
                    raise ValidationError(f"{rel}: nested mob_effect declarations are not allowed")
                effect_id = f"{mod_id}:{name}"
                validate_mob_effect_json(rel, json.loads(raw.decode("utf-8")))
                declared_effects.add(effect_id)
            elif sub.startswith("entity_type/") and sub.endswith(".json"):
                if "/" in sub.removeprefix("entity_type/"):
                    raise ValidationError(f"{rel}: nested entity types are not allowed")
                validate_entity_type_json(rel, json.loads(raw.decode("utf-8")))
            elif sub.startswith("creative_tab/") and sub.endswith(".json"):
                if "/" in sub.removeprefix("creative_tab/"):
                    raise ValidationError(f"{rel}: nested creative tabs are not allowed")
                if horizon_has(CREATIVE_TABS_SINCE, horizon_pin) is False:
                    raise ValidationError(
                        f"{rel}: content mods' creative tabs need Horizon {CREATIVE_TABS_SINCE[:9]} (2026-10-30) or "
                        f"later; this mod builds against {(horizon_pin or 'the checked-out horizon/')[:24]}. Repin native/horizon-native.json and the mixin "
                        "bundle's horizon_revision to a newer Horizon.")
                for item in validate_creative_tab_json(rel, json.loads(raw.decode("utf-8"))):
                    tab_items.append((rel, item))
            elif sub.startswith("menu/") and sub.endswith(".json"):
                # Menu types (26.4.1): {"slots": 1-256, "data_slots": 0-256, "results": [slot, ...]}.
                menu = json.loads(raw.decode("utf-8"))
                slots = menu.get("slots")
                if "/" in sub.removeprefix("menu/") or type(slots) is not int or not 1 <= slots <= 256:
                    raise ValidationError(f"{rel}: a menu type is menu/<name>.json with \"slots\" from 1 to 256")
            elif sub.startswith("fluid/") and sub.endswith(".json"):
                # A fluid's look; with "world" it's also a block, and a bucket unless that says no.
                name = sub.removeprefix("fluid/").removesuffix(".json")
                fluid = json.loads(raw.decode("utf-8"))
                unknown = set(fluid) - {"sprite", "tint", "bucket_item", "light_level", "world"}
                if "/" in name or unknown:
                    raise ValidationError(f"{rel}: a fluid is fluid/<name>.json; unknown keys {sorted(unknown)}")
                if isinstance(fluid.get("world"), dict):
                    fluid_id = f"{mod_id}:{name}"
                    if fluid["world"].get("bucket", True):
                        declared_ids.add(fluid.get("bucket_item", f"{fluid_id}_bucket"))
            else:
                raise ValidationError(f"{rel}: data/{mod_id}/horizon/ holds block/, item/, mob_effect/, "
                                      "entity_type/, creative_tab/, menu/ and fluid/*.json only")

    for rel, item in tab_items:
        # Horizon silently leaves out items nobody registers: a typo would just vanish from the tab.
        if item.startswith(f"{mod_id}:") and item not in declared_ids:
            raise ValidationError(f"{rel}: {item} is not one of this mod's items or block items")
    for rel, rem in remainders:
        if not VANILLA_ID_RE.match(rem) and rem not in declared_ids:
            raise ValidationError(
                f"{rel}: crafting_remainder {rem!r} is neither a vanilla item nor declared by {mod_id}"
            )

    return manifest_text, manifest, files


def validate_native_dir(
    mod_id: str, native_dir: Path, src_dir: Path
) -> tuple[bytes, dict, list[tuple[str, bytes]]]:
    manifest_path = native_dir / "horizon-native.json"
    if not manifest_path.is_file():
        raise ValidationError(f"missing {manifest_path}")
    manifest_bytes = manifest_path.read_bytes()
    manifest = json.loads(manifest_bytes.decode("utf-8"))

    unknown = set(manifest.keys()) - NATIVE_JSON_KEYS
    if unknown:
        raise ValidationError(f"{manifest_path}: unknown keys {sorted(unknown)}")
    if manifest.get("schema") != 1:
        raise ValidationError(f"{manifest_path}: schema must be 1")
    if manifest.get("id") != mod_id or not ID_RE.match(mod_id):
        raise ValidationError(f"{manifest_path}: id must be {mod_id!r}")
    if not manifest.get("version") or not manifest.get("game"):
        raise ValidationError(f"{manifest_path}: version and game are required")
    if manifest.get("horizon") is not None and not HEX40_RE.match(str(manifest.get("horizon", ""))):
        raise ValidationError(f"{manifest_path}: horizon, if set, must be a 40-digit lowercase hex commit SHA")
    if manifest.get("mixins") is not None and not HEX40_RE.match(str(manifest.get("mixins", ""))):
        raise ValidationError(f"{manifest_path}: mixins, if set, must be a 40-digit lowercase hex commit SHA")
    hooks = manifest.get("hooks")
    if hooks is not None and (not isinstance(hooks, int) or hooks < 1):
        raise ValidationError(f"{manifest_path}: hooks must be a positive integer")

    mixin_dir = native_dir / "mixins" / mod_id
    mixin_toml_path = mixin_dir / "horizon-mixin.toml"
    if not mixin_toml_path.is_file():
        raise ValidationError(f"missing {mixin_toml_path}")
    mixin_toml = tomllib.loads(mixin_toml_path.read_text(encoding="utf-8"))

    mod_sec = mixin_toml.get("mod", {})
    compat_sec = mixin_toml.get("compatibility", {})
    # horizon-mixins reads this file with deny_unknown_fields (horizon-mixins-core manifest.rs).
    unknown_top = set(mixin_toml) - MIXIN_TOP_KEYS
    if unknown_top:
        raise ValidationError(f"{mixin_toml_path}: unknown table(s) {sorted(unknown_top)}; horizon-mixins allows {sorted(MIXIN_TOP_KEYS)}")
    unknown_mod = set(mod_sec) - MIXIN_MOD_KEYS
    if unknown_mod:
        raise ValidationError(f"{mixin_toml_path}: [mod] has {sorted(unknown_mod)}; horizon-mixins allows only {sorted(MIXIN_MOD_KEYS)}")
    if not any(mixin_toml.get(k) for k in ("injection", "bridge", "module", "state")):
        raise ValidationError(f"{mixin_toml_path}: declares no [[injection]], [[bridge]], [[module]] or [[state]]; horizon-mixins refuses an empty bundle")
    unknown_compat = set(compat_sec) - {"horizon_revision"}
    if unknown_compat:
        raise ValidationError(f"{mixin_toml_path}: [compatibility] has {sorted(unknown_compat)}; horizon-mixins allows only ['horizon_revision']")
    if mod_sec.get("id") != mod_id:
        raise ValidationError(f"{mixin_toml_path}: [mod].id must be {mod_id!r}")
    if mod_sec.get("version") != manifest["version"]:
        raise ValidationError(
            f"{mixin_toml_path}: [mod].version ({mod_sec.get('version')!r}) != horizon-native.json ({manifest['version']!r})"
        )
    if compat_sec.get("horizon_revision") and manifest.get("horizon") and compat_sec.get("horizon_revision") != manifest["horizon"]:
        raise ValidationError(
            f"{mixin_toml_path}: [compatibility].horizon_revision != horizon-native.json horizon"
        )

    bundle_files: list[tuple[str, bytes]] = []
    for p in sorted(mixin_dir.rglob("*")):
        if p.is_symlink():
            raise ValidationError(f"{p}: symlinks are not allowed in native bundles")
        if p.is_file():
            rel = p.relative_to(mixin_dir).as_posix()
            if not (rel.endswith(".rs") or rel.endswith(".toml") or rel.startswith("data/")):
                raise ValidationError(
                    f"{p}: native bundle only allows .rs, .toml, or data/* inside mixins/{mod_id}/"
                )
            bundle_files.append((f"mixins/{mod_id}/{rel}", p.read_bytes()))

    # Also bundle pure domain Rust sources from src/ under mixins/<id>/src/ if not already present
    existing_names = {name for name, _ in bundle_files}
    if src_dir.is_dir():
        for p in sorted(src_dir.rglob("*.rs")):
            rel = p.relative_to(src_dir).as_posix()
            entry_name = f"mixins/{mod_id}/src/{rel}"
            if entry_name not in existing_names:
                bundle_files.append((entry_name, p.read_bytes()))

    bundle_files.sort(key=lambda item: item[0])
    return manifest_bytes, manifest, bundle_files


def validate_crates(mod_dir: Path) -> None:
    """Refuse a dependency the game's build of the mod would not have: cargo finds it here, the launcher does not."""
    hooks = mod_dir / "hooks" / "Cargo.toml"
    ours = {"mod_api", "rekkit_hooks", "rekkit_core"}  # and the mod's own crate, whatever its name there
    for name, spec in tomllib.loads(hooks.read_text(encoding="utf-8")).get("dependencies", {}).items():
        if isinstance(spec, dict) and "path" in spec and name not in ours and spec["path"] != "..":
            raise ValidationError(f"{hooks}: {name}: a package carries no other local crate than "
                                  f"{', '.join(sorted(ours))} and the mod's own")
    if not (HORIZON_GIT / ".git").exists():
        return  # the game's list of crates is in its Cargo.lock
    pin = package_hooks.pins(package_hooks.load_lock("HEAD"))
    try:
        package_hooks.own_crates(mod_dir / "Cargo.toml", pin, package_hooks.KNOWN)
        package_hooks.own_crates(hooks, pin, package_hooks.KNOWN + package_hooks.SHARED)
    except SystemExit as exc:
        raise ValidationError(str(exc)) from None


def validate_registrations(mod_dir: Path) -> None:
    """What a content file needs the hooks to register too. A recipe `type` of the mod's own without its serializer:
    the game skips the file. A living entity type without declared attributes: the game logs an error each tick. Log lines
    without the logger that brings them to the game's log: nobody sees them."""
    mod_id = mod_dir.name
    hooks = "\n".join(p.read_text(encoding="utf-8") for p in sorted((mod_dir / "hooks" / "src").rglob("*.rs")))
    code = hooks + "\n".join(p.read_text(encoding="utf-8") for p in sorted((mod_dir / "src").rglob("*.rs")))
    data = mod_dir / "content" / "data"
    for path in sorted(data.glob("*/recipe/**/*.json")):
        recipe = json.loads(path.read_text(encoding="utf-8"))
        kind = recipe.get("type") if isinstance(recipe, dict) else None
        if not isinstance(kind, str) or not kind.startswith(f"{mod_id}:"):
            continue
        if "recipe_serializer" not in hooks or f'"{kind}"' not in code:
            raise ValidationError(
                f"{path}: the hooks register no recipe serializer {kind}, so the game skips this file: in `register`, "
                f"r.register_recipe_type(\"{kind}\") and r.register_raw_recipe_serializer(\"{kind}\", \"{kind}\")")
    if re.search(r"\blog::(?:error|warn|info)!", code) and not (
            "logging::register(" in hooks and "logging::write_down(" in hooks):
        print(f"[WARN] {mod_dir.name}: its log lines, errors too, never reach the game's log: its hooks do not call "
              "rekkit_hooks::logging::register() and logging::write_down(host) (see mods/example_mod/hooks/src/lib.rs)")
    for path in sorted(data.glob(f"{mod_id}/horizon/entity_type/*.json")):
        entity = json.loads(path.read_text(encoding="utf-8"))
        if "item" not in entity and "declare_entity_attributes" not in hooks:  # a thrown one has an item, no attributes
            print(f"[WARN] {path}: a mob whose hooks never call r.declare_entity_attributes(\"{path.stem}\", "
                  f"\"{entity.get('template')}\", ...) has no live attributes; the call replaces the file's "
                  f"\"attributes\", so give it the same values")


TOOLTIP_CODE = re.compile(r"TooltipEvent<|\blines\s*\.\s*(?:push|extend|insert)\(")


def invisible_lines(hooks_src: Path) -> list[tuple[Path, int, str]]:
    """The tooltip lines a mod draws in a colour whose top byte, its opacity, is 0: (file, line number, colour as written).
    Looks at every function that takes the tooltip event or adds to `lines`, whatever helper or closure passes the colour
    on, and follows a constant to the file that sets it."""
    sources = {p: re.sub(r"//[^\r\n]*", "", p.read_text(encoding="utf-8")) for p in sorted(hooks_src.rglob("*.rs"))}
    own = {p: {n: int(v, 16) for n, v in re.findall(r"\bconst (\w+): u32 = (0x[0-9A-Fa-f_]+);", s)} for p, s in sources.items()}
    found = []
    for path, source in sources.items():
        starts = [m.start() for m in re.finditer(r"(?m)^\s*(?:pub(?:\([^)]*\))?\s+)?(?:const\s+)?fn \w+", source)] + [len(source)]
        for start, end in zip(starts, starts[1:]):
            body = source[start:end]
            if not TOOLTIP_CODE.search(body) or "(Text, u32)" not in body and "TooltipEvent<" not in body and "Text::" not in body:
                continue
            for word in re.finditer(r"\b0x[0-9A-Fa-f_]{6,}\b|\b(?:(\w+)::)?([A-Z][A-Z0-9_]*)\b", body):
                if word[0].startswith("0x"):
                    colour = int(word[0], 16)
                elif word[1]:
                    colour = next((c[word[2]] for p, c in own.items() if p.stem == word[1] and word[2] in c), None)
                else:
                    colour = own[path].get(word[2])
                if colour is not None and colour >> 24 == 0:
                    found.append((path, source.count("\n", 0, start + word.start()) + 1, word[0]))
    return found


def validate_registry_toml(mod_dir: Path) -> None:
    reg_path = mod_dir / "horizon-registry.toml"
    if not reg_path.is_file():
        raise ValidationError(f"missing {reg_path}")
    try:
        reg = tomllib.loads(reg_path.read_text(encoding="utf-8"))
    except tomllib.TOMLDecodeError as exc:
        raise ValidationError(f"{reg_path}: {exc}") from exc
    unknown = set(reg.keys()) - REGISTRY_TOML_KEYS
    if unknown:
        raise ValidationError(f"{reg_path}: unknown keys {sorted(unknown)}")
    summary = reg.get("summary", "")
    if not summary or len(summary) > 160 or "\n" in summary:
        raise ValidationError(f"{reg_path}: summary must be 1..160 chars on a single line")
    for req in ("name", "description", "authors", "license"):
        if not reg.get(req):
            raise ValidationError(f"{reg_path}: missing required key {req!r}")


def asset_gaps(mod_dir: Path) -> list[dict]:
    """What Minecraft 26.4.1 needs for every registered block, item and effect to load and render, and
    is missing: blockstate, block and item models, item model definition (items/*.json, new since
    1.21.4), the textures those models name, a particle texture for models with their own elements,
    mob effect icons, lang names, the sound files sounds.json names, and every item and block item in one
    of the mod's creative tabs (with its title translated). A block or item drawn only
    with vanilla models is a placeholder gap, unless asset-map.json lists it in "vanilla_ok" (it
    borrows a vanilla look on purpose). Each gap is {path, for, why}; the New assets step makes one
    feature per gap."""
    mod_id = mod_dir.name
    assets = mod_dir / "content" / "assets" / mod_id
    data = mod_dir / "content" / "data" / mod_id / "horizon"
    gaps: list[dict] = []
    seen: set[str] = set()
    try:
        vanilla_ok = set(json.loads((mod_dir / "asset-map.json").read_text(encoding="utf-8")).get("vanilla_ok", []))
    except (OSError, ValueError):
        vanilla_ok = set()

    def gap(path: str, owner: str, why: str) -> None:
        if path not in seen:
            seen.add(path)
            gaps.append({"path": path, "for": owner, "why": why})

    made, wrong = atlas_sprites.read(mod_dir)
    for why in wrong:
        gap(f"assets/minecraft/atlases#{len(gaps)}", mod_id, why)

    def load(path: Path) -> dict:
        try:
            return json.loads(path.read_text(encoding="utf-8"))
        except (OSError, ValueError):
            return {}

    def own(ref: str) -> str | None:
        """The path inside this mod's namespace that `ref` (ns:path) names, or None for another namespace."""
        ns, _, rest = ref.partition(":") if ":" in ref else ("minecraft", "", ref)
        return rest if ns == mod_id else None

    def check_model(ref: str, owner: str, depth: int = 0) -> None:
        rel = own(ref)
        if rel is None or depth > 8:
            return
        path = assets / "models" / f"{rel}.json"
        if not path.is_file():
            gap(f"assets/{mod_id}/models/{rel}.json", owner, "model named by a blockstate or item definition")
            return
        model = load(path)
        textures = model.get("textures", {})
        for value in textures.values():
            if isinstance(value, str) and not value.startswith("#") and (tex := own(value)) is not None:
                if f"{mod_id}:{tex}" not in made and not (assets / "textures" / f"{tex}.png").is_file():
                    gap(f"assets/{mod_id}/textures/{tex}.png", owner, "texture named by a model")
        if model.get("elements") and "particle" not in textures:
            gap(f"assets/{mod_id}/models/{rel}.json#particle", owner, "a model with its own elements needs a particle texture")
        if isinstance(model.get("parent"), str):
            check_model(model["parent"], owner, depth + 1)

    def models_in(node: object) -> list[str]:
        found = []
        if isinstance(node, dict):
            for key, value in node.items():
                if key == "model" and isinstance(value, str):
                    found.append(value)
                else:
                    found += models_in(value)
        elif isinstance(node, list):
            for item in node:
                found += models_in(item)
        return found

    def check_refs(refs: list[str], name: str, kind: str, owner: str) -> None:
        for ref in refs:
            check_model(ref, owner)
        if refs and all(own(r) is None for r in refs) and name not in vanilla_ok:
            gap(f"assets/{mod_id}/textures/{kind}/{name}.png", owner,
                "placeholder: drawn only with vanilla models (or list it in asset-map.json vanilla_ok)")

    def check_item_definition(name: str, owner: str) -> None:
        path = assets / "items" / f"{name}.json"
        if not path.is_file():
            gap(f"assets/{mod_id}/items/{name}.json", owner, "item model definition (required since 1.21.4)")
            return
        check_refs(models_in(load(path)), name, "item", owner)

    lang = load(assets / "lang" / "en_us.json")
    for block in sorted((data / "block").glob("*.json")) if (data / "block").is_dir() else []:
        name, owner = block.stem, f"{mod_id}:{block.stem}"
        states = assets / "blockstates" / f"{name}.json"
        if not states.is_file():
            gap(f"assets/{mod_id}/blockstates/{name}.json", owner, "blockstate definition")
        else:
            check_refs(models_in(load(states)), name, "block", owner)
        if load(block).get("item", True) and (assets / "items" / f"{name}.json").is_file():
            # A block's item usually shows the block model: no separate placeholder gap for it.
            for ref in models_in(load(assets / "items" / f"{name}.json")):
                check_model(ref, owner)
        elif load(block).get("item", True):
            check_item_definition(name, owner)
        if f"block.{mod_id}.{name}" not in lang:
            gap(f"assets/{mod_id}/lang/en_us.json#block.{mod_id}.{name}", owner, "display name")
    for item in sorted((data / "item").glob("*.json")) if (data / "item").is_dir() else []:
        name, owner = item.stem, f"{mod_id}:{item.stem}"
        check_item_definition(name, owner)
        if f"item.{mod_id}.{name}" not in lang:
            gap(f"assets/{mod_id}/lang/en_us.json#item.{mod_id}.{name}", owner, "display name")
    # Every item and block item in one of the mod's creative tabs (without one, an item is only in search).
    in_tabs: set[str] = set()
    for tab in sorted((data / "creative_tab").glob("*.json")) if (data / "creative_tab").is_dir() else []:
        spec = load(tab)
        in_tabs |= {contract_check.tab_item(i) for i in spec.get("items", [])}
        title = spec.get("title", "")
        key = f"itemGroup.{mod_id}.{tab.stem}"
        if key not in lang and (not isinstance(title, str) or "." in title and title not in lang):
            gap(f"assets/{mod_id}/lang/en_us.json#{key}", f"{mod_id}:{tab.stem}", "creative tab title")
    # A few originals put an item in one of vanilla's tabs: the outline entry names it ("vanilla_tab"), and the hooks add it.
    outline = _ROOT / "planning" / "mods" / f"{mod_id}.features.json"
    hooks = _ROOT / "mods" / mod_id / "hooks" / "src"
    if outline.is_file() and any("fn edit_creative_mode_tab_contents" in f.read_text(encoding="utf-8")
                                 for f in hooks.rglob("*.rs")):
        entries = load(outline)
        in_tabs |= {f"{mod_id}:{e['id']}" for kind in ("blocks", "items") for e in entries.get(kind, [])
                    if str(e.get("vanilla_tab", "")).startswith("minecraft:")}
    tab_file = f"data/{mod_id}/horizon/creative_tab/{mod_id}.json"
    for kind in ("block", "item"):
        for f in sorted((data / kind).glob("*.json")) if (data / kind).is_dir() else []:
            if kind == "block" and not load(f).get("item", True):
                continue
            if f"{mod_id}:{f.stem}" not in in_tabs:
                gap(f"{tab_file}#{mod_id}:{f.stem}", f"{mod_id}:{f.stem}", "not in any creative tab of the mod")
    for effect in sorted((data / "mob_effect").glob("*.json")) if (data / "mob_effect").is_dir() else []:
        name, owner = effect.stem, f"{mod_id}:{effect.stem}"
        if not (assets / "textures" / "mob_effect" / f"{name}.png").is_file():
            gap(f"assets/{mod_id}/textures/mob_effect/{name}.png", owner, "effect icon")
        if f"effect.{mod_id}.{name}" not in lang:
            gap(f"assets/{mod_id}/lang/en_us.json#effect.{mod_id}.{name}", owner, "display name")
    for event, spec in load(assets / "sounds.json").items():
        for sound in spec.get("sounds", []) if isinstance(spec, dict) else []:
            ref = sound.get("name") if isinstance(sound, dict) else sound
            if isinstance(ref, str) and (rel := own(ref)) is not None and not (assets / "sounds" / f"{rel}.ogg").is_file():
                gap(f"assets/{mod_id}/sounds/{rel}.ogg", f"{mod_id}:{event}", "sound named by sounds.json")
    return gaps


def write_deterministic_zip(out_path: Path, entries: list[tuple[str, bytes]]) -> str:
    out_path.parent.mkdir(parents=True, exist_ok=True)
    partial = out_path.with_suffix(out_path.suffix + ".partial")
    with zipfile.ZipFile(partial, "w", compression=zipfile.ZIP_DEFLATED) as zf:
        for name, data in entries:
            info = zipfile.ZipInfo(filename=name, date_time=(1980, 1, 1, 0, 0, 0))
            info.compress_type = zipfile.ZIP_DEFLATED
            info.external_attr = 0o100644 << 16
            zf.writestr(info, data)
    partial.replace(out_path)
    return hashlib.sha256(out_path.read_bytes()).hexdigest()


def process_mod(mod_dir: Path, pack: bool) -> None:
    mod_id = mod_dir.name
    cargo_path = mod_dir / "Cargo.toml"
    if not cargo_path.is_file():
        raise ValidationError(f"missing {cargo_path}")
    cargo_toml = tomllib.loads(cargo_path.read_text(encoding="utf-8"))
    cargo_version = cargo_toml.get("package", {}).get("version")

    validate_registry_toml(mod_dir)
    try:
        pin = json.loads((mod_dir / "native" / "horizon-native.json").read_text(encoding="utf-8")).get("horizon")
    except (OSError, ValueError):
        pin = None
    manifest_text, content_manifest, content_files = validate_content_dir(mod_id, mod_dir / "content", pin)
    # 26.4.1 compiles a mod's hooks/ crate; the older mixin bundle in native/ is only for a mod that still has one.
    has_native = (mod_dir / "native").is_dir()
    if has_native:
        native_bytes, native_manifest, native_files = validate_native_dir(
            mod_id, mod_dir / "native", mod_dir / "src"
        )
    elif (mod_dir / "hooks" / "Cargo.toml").is_file():
        validate_crates(mod_dir)
        native_manifest = {"version": cargo_version, "hooks": "mod_api"}
        native_files = sorted((mod_dir / "hooks" / "src").rglob("*.rs"))
    else:
        raise ValidationError(f"{mod_id}: needs a hooks/ crate (26.4.1) or a native/ bundle")

    if (mod_dir / "hooks" / "src").is_dir():
        validate_registrations(mod_dir)
        if unseen := invisible_lines(mod_dir / "hooks" / "src"):
            raise ValidationError("a tooltip line is drawn see-through, so no player sees it (the top byte is its opacity and "
                                  "the rest is blue, green, red: an opaque grey is 0xFFAA_AAAA, yellow 0xFF55_FFFF): "
                                  + "; ".join(f"{path}:{line} in {colour}" for path, line, colour in unseen))

    if not (cargo_version == content_manifest["version"] == native_manifest["version"]):
        raise ValidationError(
            f"{mod_id}: version mismatch across Cargo.toml ({cargo_version}), "
            f"content/horizon-mod.toml ({content_manifest['version']}), "
            f"and native/horizon-native.json ({native_manifest['version']})"
        )

    print(
        f"[OK] Validated {mod_id} v{cargo_version} "
        f"(content files: {len(content_files)}, native sources: {len(native_files)}, "
        f"hooks API: {native_manifest.get('hooks')})"
    )

    if pack:
        out_dir = TARGET_ROOT / "mods" / mod_id / "horizon-mod"
        hmod_path = out_dir / f"{mod_id}.hmod"
        hmod_entries = [("horizon-mod.toml", manifest_text.encode("utf-8")), *content_files]
        hmod_sha = write_deterministic_zip(hmod_path, hmod_entries)
        print(f"     -> Built {hmod_path} ({hmod_path.stat().st_size} bytes, sha256={hmod_sha[:16]}...)")

        if not has_native:
            print(f"[NOTE] {hmod_path.name} has {mod_id}'s content only, and there is no .hnmod: its code is in hooks/. "
                  f"The package with the code: make package-mod MOD={mod_id} -> target/package/{mod_id}")
            return
        hnmod_path = out_dir / f"{mod_id}.hnmod"
        hnmod_entries = [("horizon-native.json", native_bytes), *native_files]
        hnmod_sha = write_deterministic_zip(hnmod_path, hnmod_entries)
        print(f"     -> Built {hnmod_path} ({hnmod_path.stat().st_size} bytes, sha256={hnmod_sha[:16]}...)")


def main() -> int:
    parser = argparse.ArgumentParser(description="Validate and package Rekkit mods (.hmod + .hnmod).")
    parser.add_argument("--mod", help="Specific mod ID under ./mods/ to process (default: all)")
    parser.add_argument("--check-only", action="store_true", help="Only validate manifests and files")
    parser.add_argument("--complete", action="store_true",
                        help="Also fail when an asset 26.4.1 needs is missing (the New assets step's check)")
    parser.add_argument("--gaps", action="store_true",
                        help="Print the missing assets as JSON (exit 1 if any) and nothing else")
    args = parser.parse_args()

    mods_root = Path("mods")
    if args.mod:
        mod_dirs = [mods_root / args.mod]
    else:
        mod_dirs = sorted(p for p in mods_root.iterdir() if p.is_dir() and (p / "Cargo.toml").is_file())

    if not mod_dirs:
        print("No mods found under ./mods/", file=sys.stderr)
        return 1

    if args.gaps:
        found = [{"mod": d.name, **g} for d in mod_dirs for g in asset_gaps(d)]
        print(json.dumps(found, indent=2))
        return 1 if found else 0

    try:
        for mod_dir in mod_dirs:
            process_mod(mod_dir, pack=not args.check_only)
            if args.complete and (found := asset_gaps(mod_dir)):
                listed = "\n".join(f"  {g['path']} ({g['for']}: {g['why']})" for g in found)
                raise ValidationError(f"{mod_dir.name}: {len(found)} asset(s) missing:\n{listed}")
            if args.complete and mod_dir.name != "example_mod" and (found := contract_check.check(mod_dir.name)):
                listed = "\n".join(f"  {p['for']}: [{p['kind']} -> {p['owner']}] {p['why']}" for p in found[:60])
                more = f"\n  ... and {len(found) - 60} more (make contract-check MOD={mod_dir.name})" if len(found) > 60 else ""
                raise ValidationError(f"{mod_dir.name}: {len(found)} difference(s) from the original (its contract):\n{listed}{more}")
    except ValidationError as exc:
        print(f"[ERROR] {exc}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
=======
#!/usr/bin/env python3
"""
Validate and package Rekkit mods into Horizon's Dual-Artifact formats:
  1. Content Mod (.hmod): data/ and assets/ with horizon-mod.toml (API 0.2, registries).
  2. Native Mod (.hnmod): horizon-native.json + mixins/<id>/ source bundle (NATIVE_HOOKS_API).

Implements the exact validation rules of:
  - horizon/crates/horizon-mods/src/manifest.rs
  - horizon/crates/horizon-mods/src/content.rs
  - horizon/crates/horizon-mods/src/index/native.rs
  - horizon/crates/horizon-mods/src/index/registry.rs
"""

from __future__ import annotations

import argparse
import functools
import hashlib
import json
import re
import subprocess
import sys
import tomllib
import zipfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import atlas_sprites  # noqa: E402
import checkout  # noqa: E402
import contract_check  # noqa: E402
import package_hooks  # noqa: E402

import os, sys
_ROOT = Path(__file__).resolve().parents[1]

def _target_root() -> Path:
    """target/ on the connected external drive (macOS: a real mount under /Volumes, not the boot
    volume's symlink), else ROOT/target. REKKIT_TARGET_DIR overrides."""
    if os.environ.get("REKKIT_TARGET_DIR"):
        return Path(os.environ["REKKIT_TARGET_DIR"]).resolve()
    if sys.platform == "darwin":
        vols = Path("/Volumes")
        try:
            for v in sorted(vols.iterdir()):
                if not v.is_symlink() and os.path.ismount(v) and os.access(v, os.W_OK):
                    return v / "rekkit-target"
        except OSError:
            pass
    return _ROOT / "target"


TARGET_ROOT = _target_root()

ID_RE = re.compile(r"^[a-z0-9_]{1,64}$")
NS_RE = re.compile(r"^[a-z0-9_.-]{1,64}$")
PATH_PART_RE = re.compile(r"^[a-z0-9_.-]+$")
VANILLA_ID_RE = re.compile(r"^minecraft:[a-z0-9_./-]+$")
HEX40_RE = re.compile(r"^[0-9a-f]{40}$")
RESERVED_NAMESPACES = {"minecraft", "c", "horizon"}

MANIFEST_KEYS = {
    "id",
    "name",
    "version",
    "description",
    "authors",
    "api",
    "side",
    "capabilities",
    "namespaces",
    "experimental",
}
NATIVE_JSON_KEYS = {"schema", "id", "version", "game", "horizon", "mixins", "hooks"}
REGISTRY_TOML_KEYS = {"name", "summary", "description", "authors", "license"}
BLOCK_FILE_KEYS = {"template", "properties", "shapes", "collision_shapes", "default_state", "state_properties", "connects_to", "thickness", "wood_type", "wall_block", "item", "components",
                   "shapes_from_block_entity", "state_light"}
BLOCK_PROP_KEYS = {
    "hardness",
    "explosion_resistance",
    "light",
    "requires_tool",
    "random_ticks",
    "dynamic_light",
    "friction",
    "map_color",
    "sounds",
    "render_shape",
    "push_reaction",
    "occludes",
    "destroy_overlay",
    "instrument",
    "ignited_by_lava",
    "replaceable",
    "skip_same_block_faces",
    "redstone_conductor",
}
BLOCK_PROP_BOOLS = {"occludes", "destroy_overlay", "ignited_by_lava", "replaceable", "skip_same_block_faces", "redstone_conductor"}
BLOCK_PROP_NAMES = {
    "render_shape": {"MODEL", "ENTITYBLOCK_ANIMATED", "INVISIBLE"},
    "push_reaction": {"PUSH_PULL", "PUSH", "POPPED", "IMMOVEABLE", "IGNORE_ENTITY"},
}
# Vanilla's NoteBlockInstrument constants, as Horizon's content.rs names them.
NOTE_INSTRUMENTS = set((
    "HARP BASEDRUM SNARE HAT BASS FLUTE BELL GUITAR CHIME XYLOPHONE IRON_XYLOPHONE "
    "COW_BELL DIDGERIDOO BIT BANJO PLING TRUMPET TRUMPET_EXPOSED TRUMPET_OXIDIZED "
    "TRUMPET_WEATHERED ZOMBIE SKELETON CREEPER DRAGON WITHER_SKELETON PIGLIN CUSTOM_HEAD "
).split())
ITEM_FILE_KEYS = {"template", "max_stack_size", "rarity", "crafting_remainder", "components"}
RESOURCE_ID = re.compile(r"[a-z0-9_.-]+:[a-z0-9_./-]+")
ENTITY_TYPE_KEYS = {"template", "shadow_radius", "shadow_strength", "item", "damage", "attributes",
                    "passenger_attachments", "sounds", "width", "height", "allowed_in_peaceful", "baby",
                    "experience_multiplier"}
MOB_EFFECT_KEYS = {"category", "color", "sort_order", "attribute_modifiers"}  # Horizon's reader checks their contents
CREATIVE_TAB_KEYS = {"title", "icon", "items", "before", "after"}
# Content mods' own creative tabs (data/<id>/horizon/creative_tab/) arrived in this Horizon commit.
CREATIVE_TABS_SINCE = "74ff545e60fbda2377255effa9c52fc0c346ec5d"
# Mods' own entity types (data/<id>/horizon/entity_type/) are documented since this one.
ENTITY_TYPES_SINCE = "6a4d572e4eefe030dd6703eaae4367ded7d084e6"
HORIZON_GIT = checkout.shared("horizon")
EFFECT_CATEGORIES = {"beneficial", "harmful", "neutral"}
RARITIES = {"common", "uncommon", "rare", "epic"}
ITEM_ID_RE = re.compile(r"^[a-z0-9_.-]+:[a-z0-9_./-]+$")


# Keys horizon-mixins accepts in horizon-mixin.toml (horizon-mixins-core/src/manifest.rs, rev 3f99a5c).
MIXIN_TOP_KEYS = {"mod", "compatibility", "injection", "bridge", "module", "state"}
MIXIN_MOD_KEYS = {"id", "version", "priority"}


class ValidationError(Exception):
    pass


def check_content_path(rel_path: str) -> None:
    parts = rel_path.split("/")
    if len(parts) < 3 or parts[0] not in ("assets", "data"):
        raise ValidationError(f"{rel_path!r} is not a plain assets/ or data/ path")
    for part in parts[1:]:
        if not part or part in (".", "..") or not PATH_PART_RE.match(part):
            raise ValidationError(f"{rel_path!r} contains invalid resource path segment {part!r}")


def validate_components(rel_path: str, components: object, allow_stack_and_rarity: bool) -> None:
    if not isinstance(components, dict):
        raise ValidationError(f"{rel_path}: components must be a JSON object")
    for k, v in components.items():
        removed = k.startswith("!")
        kind = k[1:] if removed else k
        if not VANILLA_ID_RE.match(kind):
            raise ValidationError(f"{rel_path}: component {k!r} is not a vanilla type (minecraft:...)")
        short = kind.removeprefix("minecraft:")
        if not allow_stack_and_rarity and short in ("max_stack_size", "rarity"):
            raise ValidationError(f"{rel_path}: component {k!r}: set {short} on the item directly")
        if removed:
            if v != {}:
                raise ValidationError(f"{rel_path}: removal component {k!r} must have value {{}}")
            continue
        if short == "max_stack_size":
            if not isinstance(v, int) or isinstance(v, bool) or not (1 <= v <= 99):
                raise ValidationError(f"{rel_path}: component {k!r} must be 1..99")
        elif short == "rarity":
            if not isinstance(v, str) or v not in RARITIES:
                raise ValidationError(f"{rel_path}: component {k!r} must be one of {sorted(RARITIES)}")


@functools.cache
def vanilla_blocks() -> frozenset[str]:
    """Every block of the prepared game (target/e2e/source/<rev>/), or nothing before the first `./setup.sh`."""
    for states in sorted(TARGET_ROOT.glob("e2e/source/*/.local/horizon-client/*/assets/minecraft/blockstates")):
        if names := frozenset(f"minecraft:{p.stem}" for p in states.glob("*.json")):
            return names
    return frozenset()


def is_vanilla_block(name: object) -> bool:
    return bool(VANILLA_ID_RE.match(str(name))) and (not vanilla_blocks() or name in vanilla_blocks())


def validate_block_json(rel_path: str, data: dict) -> bool:
    unknown = set(data.keys()) - BLOCK_FILE_KEYS
    if unknown:
        raise ValidationError(f"{rel_path}: unknown keys {sorted(unknown)}")
    light = data.get("state_light")
    if light is not None:
        levels = [*light.get("values", {}).values(), light.get("default", 0)]
        if any(type(level) is not int or not 0 <= level <= 15 for level in levels):
            raise ValidationError(f"{rel_path}: state_light values are integers 0 to 15")
    template = data.get("template", "")
    if not isinstance(template, str) or not VANILLA_ID_RE.match(template):
        raise ValidationError(f"{rel_path}: template {template!r} is not a vanilla block (minecraft:...)")
    props = data.get("properties", {})
    if not isinstance(props, dict):
        raise ValidationError(f"{rel_path}: properties must be a JSON object")
    unknown_props = set(props.keys()) - BLOCK_PROP_KEYS
    if unknown_props:
        raise ValidationError(f"{rel_path}: unknown block properties {sorted(unknown_props)}")
    for key in sorted(BLOCK_PROP_BOOLS & props.keys()):
        if not isinstance(props[key], bool):
            raise ValidationError(f"{rel_path}: {key} must be true or false")
    for key, names in BLOCK_PROP_NAMES.items():
        if key in props and props[key] not in names:
            raise ValidationError(f"{rel_path}: {key} must be one of {', '.join(sorted(names))}")
    if "hardness" in props and props["hardness"] < 0 and props["hardness"] != -1:
        raise ValidationError(f"{rel_path}: hardness must be >= 0 or -1")
    if "light" in props and not (0 <= int(props["light"]) <= 15):
        raise ValidationError(f"{rel_path}: light must be 0..15")
    if "sounds" in props and not is_vanilla_block(props["sounds"]):
        raise ValidationError(f"{rel_path}: sounds {props['sounds']!r} is not a vanilla block (the block whose sounds it "
                              "has, such as minecraft:oak_planks, not a material); the game refuses the whole mod")
    if "instrument" in props and props["instrument"] not in NOTE_INSTRUMENTS:
        raise ValidationError(f"{rel_path}: instrument must be a NoteBlockInstrument name (BASEDRUM), not {props['instrument']!r}")
    has_item = bool(data.get("item", True))
    components = data.get("components", {})
    if components and not has_item:
        raise ValidationError(f"{rel_path}: components requires item = true")
    validate_components(rel_path, components, allow_stack_and_rarity=True)
    if not all(isinstance(v, str) for v in data.get("default_state", {}).values()):
        raise ValidationError(f"{rel_path}: default_state values must be strings (\"false\", not false)")
    sp = data.get("state_properties", {})
    if sp and not isinstance(sp, dict):
        raise ValidationError(f"{rel_path}: state_properties must be an object")
    for name, prop in sp.items():
        if not isinstance(name, str) or not re.match(r"^[a-z0-9_]+$", name):
            raise ValidationError(f"{rel_path}: state property name {name!r} is invalid")
        if not isinstance(prop, dict) or set(prop.keys()) - {"type", "values"}:
            raise ValidationError(f"{rel_path}: state property {name!r} must have type and optional values")
        if prop.get("type") == "boolean":
            continue
        elif prop.get("type") == "enum":
            values = prop.get("values", [])
            if not values or not all(isinstance(v, str) and re.match(r"^[a-z0-9_]+$", v) for v in values):
                raise ValidationError(f"{rel_path}: state property {name!r} enum values must be non-empty list of valid names")
        else:
            raise ValidationError(f"{rel_path}: state property {name!r} unknown type {prop.get('type')!r}")
    return has_item


def validate_item_json(rel_path: str, data: dict) -> str | None:
    unknown = set(data.keys()) - ITEM_FILE_KEYS
    if unknown:
        raise ValidationError(f"{rel_path}: unknown keys {sorted(unknown)}")
    template = data.get("template", "")
    if not isinstance(template, str) or not VANILLA_ID_RE.match(template):
        raise ValidationError(f"{rel_path}: template {template!r} is not a vanilla item (minecraft:...)")
    if "max_stack_size" in data:
        ms = data["max_stack_size"]
        if not isinstance(ms, int) or isinstance(ms, bool) or not (1 <= ms <= 99):
            raise ValidationError(f"{rel_path}: max_stack_size must be 1..99")
    if "rarity" in data and data["rarity"] not in RARITIES:
        raise ValidationError(f"{rel_path}: rarity must be one of {sorted(RARITIES)}")
    remainder = data.get("crafting_remainder")
    if remainder is not None:
        if not isinstance(remainder, str) or not ITEM_ID_RE.match(remainder):
            raise ValidationError(f"{rel_path}: crafting_remainder {remainder!r} is not a valid item id")
        if remainder == "minecraft:air":
            raise ValidationError(f"{rel_path}: crafting_remainder cannot be minecraft:air")
    validate_components(rel_path, data.get("components", {}), allow_stack_and_rarity=False)
    return remainder


def horizon_has(commit: str, pin: str | None) -> bool | None:
    """Whether Horizon at `pin` (or the checked-out horizon submodule HEAD when unpinned) includes `commit`."""
    if not (HORIZON_GIT / ".git").exists():
        return None
    target = pin or "HEAD"
    r = subprocess.run(["git", "merge-base", "--is-ancestor", commit, target], cwd=HORIZON_GIT, capture_output=True)
    if r.returncode == 1:  # a shallow clone's history is cut off: "not an ancestor" there is not known, not false
        shallow = subprocess.run(["git", "rev-parse", "--is-shallow-repository"], cwd=HORIZON_GIT,
                                 capture_output=True, text=True)
        if shallow.stdout.strip() == "true":
            return None
    return {0: True, 1: False}.get(r.returncode)


def validate_creative_tab_json(rel_path: str, data: dict) -> list[str]:
    """A creative tab as Horizon reads it (CreativeTabFile in horizon-mod-package/src/content.rs): title, icon
    and items, each an item id or a stack `{"id", "components"}`, and before/after. Returns its items' ids."""
    unknown = set(data.keys()) - CREATIVE_TAB_KEYS
    if unknown:
        raise ValidationError(f"{rel_path}: unknown keys {sorted(unknown)} (a tab has title, icon, items, before, after)")
    if not isinstance(data.get("title"), str) or not data["title"]:
        raise ValidationError(f"{rel_path}: title must be text or a lang key")
    items = data.get("items")
    if not tab_stack_ok(data.get("icon")):
        raise ValidationError(f"{rel_path}: icon must be an item id (namespace:path) or {{id, components}}")
    if not isinstance(items, list) or not items or not all(map(tab_stack_ok, items)):
        raise ValidationError(f"{rel_path}: items must be a non-empty list of item ids (namespace:path) or "
                              "{id, components}")
    for field in ("before", "after"):
        anchor = data.get(field)
        if anchor is not None and (not isinstance(anchor, str) or not ITEM_ID_RE.match(anchor)
                                   or anchor.startswith("minecraft:")):
            raise ValidationError(f"{rel_path}: {field} must name a custom tab (namespace:path)")
    return [contract_check.tab_item(i) for i in items]


def tab_stack_ok(entry: object) -> bool:
    if isinstance(entry, dict):
        return (set(entry) <= {"id", "components"} and isinstance(entry.get("id"), str)
                and bool(ITEM_ID_RE.match(entry["id"])) and isinstance(entry.get("components", {}), dict))
    return isinstance(entry, str) and bool(ITEM_ID_RE.match(entry))


def validate_mob_effect_json(rel_path: str, data: dict) -> None:
    unknown = set(data.keys()) - MOB_EFFECT_KEYS
    if unknown:
        raise ValidationError(f"{rel_path}: unknown keys {sorted(unknown)}")
    category = data.get("category")
    if category not in EFFECT_CATEGORIES:
        raise ValidationError(f"{rel_path}: category must be one of {sorted(EFFECT_CATEGORIES)}")
    color = data.get("color")
    if not isinstance(color, int) or isinstance(color, bool) or not (0 <= color <= 0xFF_FFFF):
        raise ValidationError(f"{rel_path}: color must be 0..=16777215 (0xFFFFFF)")


def validate_entity_type_json(rel_path: str, data: dict) -> None:
    """The rules of Horizon's reader (horizon-mod-package, content/entity_type.rs), so a typo fails here."""
    unknown = set(data) - ENTITY_TYPE_KEYS
    if unknown:
        raise ValidationError(f"{rel_path}: unknown keys {sorted(unknown)}")
    if not isinstance(data.get("template"), str) or not RESOURCE_ID.fullmatch(data["template"]):
        raise ValidationError(f"{rel_path}: \"template\" names the vanilla entity it is made from")
    if ("width" in data) != ("height" in data):
        raise ValidationError(f"{rel_path}: width and height are given together")
    attributes = data.get("attributes", {})
    if not isinstance(attributes, dict) or any(
            not RESOURCE_ID.fullmatch(k) or type(v) not in (int, float) for k, v in attributes.items()):
        raise ValidationError(f"{rel_path}: attributes maps attribute ids to numbers")


def validate_content_dir(mod_id: str, content_dir: Path,
                         horizon_pin: str | None = None) -> tuple[str, dict, list[tuple[str, bytes]]]:
    if (content_dir / "Cargo.toml").exists():
        raise ValidationError(
            f"{content_dir}/Cargo.toml exists: cargo-horizon-mod refuses folders with Cargo.toml (code is native)"
        )
    if (content_dir / "mod.wasm").exists():
        raise ValidationError(f"{content_dir}/mod.wasm exists: WebAssembly mod runtime is removed in Horizon")

    manifest_path = content_dir / "horizon-mod.toml"
    if not manifest_path.is_file():
        raise ValidationError(f"missing {manifest_path}")
    manifest_text = manifest_path.read_text(encoding="utf-8")
    manifest = tomllib.loads(manifest_text)

    unknown = set(manifest.keys()) - MANIFEST_KEYS
    if unknown:
        raise ValidationError(f"{manifest_path}: unknown keys {sorted(unknown)}")
    if manifest.get("id") != mod_id or not ID_RE.match(mod_id):
        raise ValidationError(f"{manifest_path}: id {manifest.get('id')!r} must match mod directory {mod_id!r}")
    if manifest.get("api") != "0.2":
        raise ValidationError(f"{manifest_path}: content mods must set api = '0.2'")
    if manifest.get("side", "client") not in ("both", "client"):
        raise ValidationError(f"{manifest_path}: content mod side must be 'both' or 'client'")
    caps = manifest.get("capabilities", [])
    if "registries" not in caps:
        raise ValidationError(f"{manifest_path}: content mod must include 'registries' in capabilities")

    extra_ns = manifest.get("namespaces", [])
    seen_ns: set[str] = set()
    for ns in extra_ns:
        if not NS_RE.match(ns):
            raise ValidationError(f"{manifest_path}: invalid namespace {ns!r}")
        if ns in RESERVED_NAMESPACES:
            raise ValidationError(f"{manifest_path}: reserved namespace {ns!r} cannot be claimed")
        if ns == mod_id or ns in seen_ns:
            raise ValidationError(f"{manifest_path}: duplicate namespace {ns!r}")
        seen_ns.add(ns)

    owned_ns = {mod_id, *extra_ns}
    files: list[tuple[str, bytes]] = []
    for top in ("assets", "data"):
        top_dir = content_dir / top
        if not top_dir.exists():
            continue
        for p in sorted(top_dir.rglob("*")):
            if p.is_symlink():
                raise ValidationError(f"{p}: symlinks are not allowed in content mods")
            if p.is_file():
                rel = p.relative_to(content_dir).as_posix()
                check_content_path(rel)
                files.append((rel, p.read_bytes()))

    files.sort(key=lambda item: item[0])
    declared_ids: set[str] = set()
    declared_effects: set[str] = set()
    remainders: list[tuple[str, str]] = []
    tab_items: list[tuple[str, str]] = []

    for rel, raw in files:
        parts = rel.split("/", 2)
        top, ns, rest = parts[0], parts[1], parts[2]
        allowed = (ns in owned_ns) or (top == "data" and ns in ("minecraft", "c") and rest.startswith("tags/"))
        # Horizon appends a mod's atlas sources to vanilla's own (docs/modding, content-mods.md).
        allowed = allowed or (top == "assets" and ns == "minecraft" and re.fullmatch(r"atlases/[a-z0-9_]+\.json", rest))
        if not allowed:
            raise ValidationError(f"{rel}: file outside owned namespaces {sorted(owned_ns)}, shared tags and minecraft's atlases")
        if ns != mod_id and top == "data" and rest.startswith("horizon/"):
            raise ValidationError(f"{rel}: blocks/items/mob_effects must be declared under data/{mod_id}/horizon/")
        if ns == mod_id and top == "data" and rest.startswith("horizon/"):
            sub = rest.removeprefix("horizon/")
            if sub.startswith("block/") and sub.endswith(".json"):
                name = sub.removeprefix("block/").removesuffix(".json")
                if "/" in name:
                    raise ValidationError(f"{rel}: nested block declarations are not allowed")
                block_id = f"{mod_id}:{name}"
                has_item = validate_block_json(rel, json.loads(raw.decode("utf-8")))
                if has_item:
                    declared_ids.add(block_id)
            elif sub.startswith("item/") and sub.endswith(".json"):
                name = sub.removeprefix("item/").removesuffix(".json")
                if "/" in name:
                    raise ValidationError(f"{rel}: nested item declarations are not allowed")
                item_id = f"{mod_id}:{name}"
                remainder = validate_item_json(rel, json.loads(raw.decode("utf-8")))
                if item_id in declared_ids:
                    raise ValidationError(f"{rel}: {item_id} collides with a block item")
                declared_ids.add(item_id)
                if remainder is not None:
                    remainders.append((rel, remainder))
            elif sub.startswith("mob_effect/") and sub.endswith(".json"):
                name = sub.removeprefix("mob_effect/").removesuffix(".json")
                if "/" in name:
                    raise ValidationError(f"{rel}: nested mob_effect declarations are not allowed")
                effect_id = f"{mod_id}:{name}"
                validate_mob_effect_json(rel, json.loads(raw.decode("utf-8")))
                declared_effects.add(effect_id)
            elif sub.startswith("entity_type/") and sub.endswith(".json"):
                if "/" in sub.removeprefix("entity_type/"):
                    raise ValidationError(f"{rel}: nested entity types are not allowed")
                validate_entity_type_json(rel, json.loads(raw.decode("utf-8")))
            elif sub.startswith("creative_tab/") and sub.endswith(".json"):
                if "/" in sub.removeprefix("creative_tab/"):
                    raise ValidationError(f"{rel}: nested creative tabs are not allowed")
                if horizon_has(CREATIVE_TABS_SINCE, horizon_pin) is False:
                    raise ValidationError(
                        f"{rel}: content mods' creative tabs need Horizon {CREATIVE_TABS_SINCE[:9]} (2026-10-30) or "
                        f"later; this mod builds against {(horizon_pin or 'the checked-out horizon/')[:24]}. Repin native/horizon-native.json and the mixin "
                        "bundle's horizon_revision to a newer Horizon.")
                for item in validate_creative_tab_json(rel, json.loads(raw.decode("utf-8"))):
                    tab_items.append((rel, item))
            elif sub.startswith("entity_type/") and sub.endswith(".json"):
                # A copy of a vanilla type (horizon/docs/modding/src/how-to/content-mods.md): a thrown item or a mob.
                entity = json.loads(raw.decode("utf-8"))
                template = entity.get("template") if isinstance(entity, dict) else None
                if "/" in sub.removeprefix("entity_type/") or not isinstance(template, str) or not ITEM_ID_RE.match(template):
                    raise ValidationError(f"{rel}: an entity type is entity_type/<name>.json with a \"template\" such as minecraft:zombie")
                if horizon_has(ENTITY_TYPES_SINCE, horizon_pin) is False:
                    raise ValidationError(f"{rel}: mods' entity types need Horizon {ENTITY_TYPES_SINCE[:9]} or later; "
                                          f"this mod pins {horizon_pin[:12]}.")
                if "item" in entity:
                    tab_items.append((rel, entity["item"]))
            elif sub.startswith("menu/") and sub.endswith(".json"):
                # Menu types (26.4.1): {"slots": 1-256, "data_slots": 0-256, "results": [slot, ...]}.
                menu = json.loads(raw.decode("utf-8"))
                slots = menu.get("slots")
                if "/" in sub.removeprefix("menu/") or type(slots) is not int or not 1 <= slots <= 256:
                    raise ValidationError(f"{rel}: a menu type is menu/<name>.json with \"slots\" from 1 to 256")
            elif sub.startswith("fluid/") and sub.endswith(".json"):
                # A fluid's look; with "world" it's also a block, and a bucket unless that says no.
                name = sub.removeprefix("fluid/").removesuffix(".json")
                fluid = json.loads(raw.decode("utf-8"))
                unknown = set(fluid) - {"sprite", "tint", "bucket_item", "light_level", "world"}
                if "/" in name or unknown:
                    raise ValidationError(f"{rel}: a fluid is fluid/<name>.json; unknown keys {sorted(unknown)}")
                if isinstance(fluid.get("world"), dict):
                    fluid_id = f"{mod_id}:{name}"
                    if fluid["world"].get("bucket", True):
                        declared_ids.add(fluid.get("bucket_item", f"{fluid_id}_bucket"))
            else:
                raise ValidationError(f"{rel}: data/{mod_id}/horizon/ holds block/, item/, mob_effect/, "
                                      "entity_type/, creative_tab/, menu/ and fluid/*.json only")

    for rel, item in tab_items:
        # Horizon silently leaves out items nobody registers: a typo would just vanish from the tab.
        if item.startswith(f"{mod_id}:") and item not in declared_ids:
            raise ValidationError(f"{rel}: {item} is not one of this mod's items or block items")
    for rel, rem in remainders:
        if not VANILLA_ID_RE.match(rem) and rem not in declared_ids:
            raise ValidationError(
                f"{rel}: crafting_remainder {rem!r} is neither a vanilla item nor declared by {mod_id}"
            )

    return manifest_text, manifest, files


def validate_native_dir(
    mod_id: str, native_dir: Path, src_dir: Path
) -> tuple[bytes, dict, list[tuple[str, bytes]]]:
    manifest_path = native_dir / "horizon-native.json"
    if not manifest_path.is_file():
        raise ValidationError(f"missing {manifest_path}")
    manifest_bytes = manifest_path.read_bytes()
    manifest = json.loads(manifest_bytes.decode("utf-8"))

    unknown = set(manifest.keys()) - NATIVE_JSON_KEYS
    if unknown:
        raise ValidationError(f"{manifest_path}: unknown keys {sorted(unknown)}")
    if manifest.get("schema") != 1:
        raise ValidationError(f"{manifest_path}: schema must be 1")
    if manifest.get("id") != mod_id or not ID_RE.match(mod_id):
        raise ValidationError(f"{manifest_path}: id must be {mod_id!r}")
    if not manifest.get("version") or not manifest.get("game"):
        raise ValidationError(f"{manifest_path}: version and game are required")
    if manifest.get("horizon") is not None and not HEX40_RE.match(str(manifest.get("horizon", ""))):
        raise ValidationError(f"{manifest_path}: horizon, if set, must be a 40-digit lowercase hex commit SHA")
    if manifest.get("mixins") is not None and not HEX40_RE.match(str(manifest.get("mixins", ""))):
        raise ValidationError(f"{manifest_path}: mixins, if set, must be a 40-digit lowercase hex commit SHA")
    hooks = manifest.get("hooks")
    if hooks is not None and (not isinstance(hooks, int) or hooks < 1):
        raise ValidationError(f"{manifest_path}: hooks must be a positive integer")

    mixin_dir = native_dir / "mixins" / mod_id
    mixin_toml_path = mixin_dir / "horizon-mixin.toml"
    if not mixin_toml_path.is_file():
        raise ValidationError(f"missing {mixin_toml_path}")
    mixin_toml = tomllib.loads(mixin_toml_path.read_text(encoding="utf-8"))

    mod_sec = mixin_toml.get("mod", {})
    compat_sec = mixin_toml.get("compatibility", {})
    # horizon-mixins reads this file with deny_unknown_fields (horizon-mixins-core manifest.rs).
    unknown_top = set(mixin_toml) - MIXIN_TOP_KEYS
    if unknown_top:
        raise ValidationError(f"{mixin_toml_path}: unknown table(s) {sorted(unknown_top)}; horizon-mixins allows {sorted(MIXIN_TOP_KEYS)}")
    unknown_mod = set(mod_sec) - MIXIN_MOD_KEYS
    if unknown_mod:
        raise ValidationError(f"{mixin_toml_path}: [mod] has {sorted(unknown_mod)}; horizon-mixins allows only {sorted(MIXIN_MOD_KEYS)}")
    if not any(mixin_toml.get(k) for k in ("injection", "bridge", "module", "state")):
        raise ValidationError(f"{mixin_toml_path}: declares no [[injection]], [[bridge]], [[module]] or [[state]]; horizon-mixins refuses an empty bundle")
    unknown_compat = set(compat_sec) - {"horizon_revision"}
    if unknown_compat:
        raise ValidationError(f"{mixin_toml_path}: [compatibility] has {sorted(unknown_compat)}; horizon-mixins allows only ['horizon_revision']")
    if mod_sec.get("id") != mod_id:
        raise ValidationError(f"{mixin_toml_path}: [mod].id must be {mod_id!r}")
    if mod_sec.get("version") != manifest["version"]:
        raise ValidationError(
            f"{mixin_toml_path}: [mod].version ({mod_sec.get('version')!r}) != horizon-native.json ({manifest['version']!r})"
        )
    if compat_sec.get("horizon_revision") and manifest.get("horizon") and compat_sec.get("horizon_revision") != manifest["horizon"]:
        raise ValidationError(
            f"{mixin_toml_path}: [compatibility].horizon_revision != horizon-native.json horizon"
        )

    bundle_files: list[tuple[str, bytes]] = []
    for p in sorted(mixin_dir.rglob("*")):
        if p.is_symlink():
            raise ValidationError(f"{p}: symlinks are not allowed in native bundles")
        if p.is_file():
            rel = p.relative_to(mixin_dir).as_posix()
            if not (rel.endswith(".rs") or rel.endswith(".toml") or rel.startswith("data/")):
                raise ValidationError(
                    f"{p}: native bundle only allows .rs, .toml, or data/* inside mixins/{mod_id}/"
                )
            bundle_files.append((f"mixins/{mod_id}/{rel}", p.read_bytes()))

    # Also bundle pure domain Rust sources from src/ under mixins/<id>/src/ if not already present
    existing_names = {name for name, _ in bundle_files}
    if src_dir.is_dir():
        for p in sorted(src_dir.rglob("*.rs")):
            rel = p.relative_to(src_dir).as_posix()
            entry_name = f"mixins/{mod_id}/src/{rel}"
            if entry_name not in existing_names:
                bundle_files.append((entry_name, p.read_bytes()))

    bundle_files.sort(key=lambda item: item[0])
    return manifest_bytes, manifest, bundle_files


def validate_crates(mod_dir: Path) -> None:
    """Refuse a dependency the game's build of the mod would not have: cargo finds it here, the launcher does not."""
    hooks = mod_dir / "hooks" / "Cargo.toml"
    ours = {"mod_api", "rekkit_hooks", "rekkit_core"}  # and the mod's own crate, whatever its name there
    for name, spec in tomllib.loads(hooks.read_text(encoding="utf-8")).get("dependencies", {}).items():
        if isinstance(spec, dict) and "path" in spec and name not in ours and spec["path"] != "..":
            raise ValidationError(f"{hooks}: {name}: a package carries no other local crate than "
                                  f"{', '.join(sorted(ours))} and the mod's own")
    if not (HORIZON_GIT / ".git").exists():
        return  # the game's list of crates is in its Cargo.lock
    pin = package_hooks.pins(package_hooks.load_lock("HEAD"))
    try:
        package_hooks.own_crates(mod_dir / "Cargo.toml", pin, package_hooks.KNOWN)
        package_hooks.own_crates(hooks, pin, package_hooks.KNOWN + package_hooks.SHARED)
    except SystemExit as exc:
        raise ValidationError(str(exc)) from None


def validate_registrations(mod_dir: Path) -> None:
    """What a content file needs the hooks to register too. A recipe `type` of the mod's own without its serializer:
    the game skips the file. A living entity type without declared attributes: the game logs an error each tick. Log lines
    without the logger that brings them to the game's log: nobody sees them."""
    mod_id = mod_dir.name
    hooks = "\n".join(p.read_text(encoding="utf-8") for p in sorted((mod_dir / "hooks" / "src").rglob("*.rs")))
    code = hooks + "\n".join(p.read_text(encoding="utf-8") for p in sorted((mod_dir / "src").rglob("*.rs")))
    data = mod_dir / "content" / "data"
    for path in sorted(data.glob("*/recipe/**/*.json")):
        recipe = json.loads(path.read_text(encoding="utf-8"))
        kind = recipe.get("type") if isinstance(recipe, dict) else None
        if not isinstance(kind, str) or not kind.startswith(f"{mod_id}:"):
            continue
        if "recipe_serializer" not in hooks or f'"{kind}"' not in code:
            raise ValidationError(
                f"{path}: the hooks register no recipe serializer {kind}, so the game skips this file: in `register`, "
                f"r.register_recipe_type(\"{kind}\") and r.register_raw_recipe_serializer(\"{kind}\", \"{kind}\")")
    if re.search(r"\blog::(?:error|warn|info)!", code) and not (
            "logging::register(" in hooks and "logging::write_down(" in hooks):
        print(f"[WARN] {mod_dir.name}: its log lines, errors too, never reach the game's log: its hooks do not call "
              "rekkit_hooks::logging::register() and logging::write_down(host) (see mods/example_mod/hooks/src/lib.rs)")
    for path in sorted(data.glob(f"{mod_id}/horizon/entity_type/*.json")):
        entity = json.loads(path.read_text(encoding="utf-8"))
        if "item" not in entity and "declare_entity_attributes" not in hooks:  # a thrown one has an item, no attributes
            print(f"[WARN] {path}: a mob whose hooks never call r.declare_entity_attributes(\"{path.stem}\", "
                  f"\"{entity.get('template')}\", ...) has no live attributes; the call replaces the file's "
                  f"\"attributes\", so give it the same values")


def invisible_lines(source: str) -> list[tuple[int, str]]:
    """The tooltip lines pushed with a colour whose top byte, its opacity, is 0: (line number, colour as written)."""
    source = re.sub(r"//[^\r\n]*", "", source)
    clear = {name for name, value in re.findall(r"\bconst (\w+): u32 = 0x([0-9A-Fa-f_]+);", source)
             if int(value, 16) >> 24 == 0}
    found = []
    for push in re.finditer(r"\blines\s*\.\s*(?:push|extend|insert)\([^;]*;", source):
        for word in re.finditer(r"\b0x[0-9A-Fa-f_]+\b|\b[A-Z][A-Z0-9_]*\b", push[0]):
            if word[0] in clear or word[0].startswith("0x") and int(word[0], 16) >> 24 == 0:
                found.append((source.count("\n", 0, push.start() + word.start()) + 1, word[0]))
    return found


def validate_registry_toml(mod_dir: Path) -> None:
    reg_path = mod_dir / "horizon-registry.toml"
    if not reg_path.is_file():
        raise ValidationError(f"missing {reg_path}")
    try:
        reg = tomllib.loads(reg_path.read_text(encoding="utf-8"))
    except tomllib.TOMLDecodeError as exc:
        raise ValidationError(f"{reg_path}: {exc}") from exc
    unknown = set(reg.keys()) - REGISTRY_TOML_KEYS
    if unknown:
        raise ValidationError(f"{reg_path}: unknown keys {sorted(unknown)}")
    summary = reg.get("summary", "")
    if not summary or len(summary) > 160 or "\n" in summary:
        raise ValidationError(f"{reg_path}: summary must be 1..160 chars on a single line")
    for req in ("name", "description", "authors", "license"):
        if not reg.get(req):
            raise ValidationError(f"{reg_path}: missing required key {req!r}")


def asset_gaps(mod_dir: Path) -> list[dict]:
    """What Minecraft 26.4.1 needs for every registered block, item and effect to load and render, and
    is missing: blockstate, block and item models, item model definition (items/*.json, new since
    1.21.4), the textures those models name, a particle texture for models with their own elements,
    mob effect icons, lang names, the sound files sounds.json names, and every item and block item in one
    of the mod's creative tabs (with its title translated). A block or item drawn only
    with vanilla models is a placeholder gap, unless asset-map.json lists it in "vanilla_ok" (it
    borrows a vanilla look on purpose). Each gap is {path, for, why}; the New assets step makes one
    feature per gap."""
    mod_id = mod_dir.name
    assets = mod_dir / "content" / "assets" / mod_id
    data = mod_dir / "content" / "data" / mod_id / "horizon"
    gaps: list[dict] = []
    seen: set[str] = set()
    try:
        vanilla_ok = set(json.loads((mod_dir / "asset-map.json").read_text(encoding="utf-8")).get("vanilla_ok", []))
    except (OSError, ValueError):
        vanilla_ok = set()

    def gap(path: str, owner: str, why: str) -> None:
        if path not in seen:
            seen.add(path)
            gaps.append({"path": path, "for": owner, "why": why})

    made, wrong = atlas_sprites.read(mod_dir)
    for why in wrong:
        gap(f"assets/minecraft/atlases#{len(gaps)}", mod_id, why)

    def load(path: Path) -> dict:
        try:
            return json.loads(path.read_text(encoding="utf-8"))
        except (OSError, ValueError):
            return {}

    def own(ref: str) -> str | None:
        """The path inside this mod's namespace that `ref` (ns:path) names, or None for another namespace."""
        ns, _, rest = ref.partition(":") if ":" in ref else ("minecraft", "", ref)
        return rest if ns == mod_id else None

    def check_model(ref: str, owner: str, depth: int = 0) -> None:
        rel = own(ref)
        if rel is None or depth > 8:
            return
        path = assets / "models" / f"{rel}.json"
        if not path.is_file():
            gap(f"assets/{mod_id}/models/{rel}.json", owner, "model named by a blockstate or item definition")
            return
        model = load(path)
        textures = model.get("textures", {})
        for value in textures.values():
            if isinstance(value, str) and not value.startswith("#") and (tex := own(value)) is not None:
                if f"{mod_id}:{tex}" not in made and not (assets / "textures" / f"{tex}.png").is_file():
                    gap(f"assets/{mod_id}/textures/{tex}.png", owner, "texture named by a model")
        if model.get("elements") and "particle" not in textures:
            gap(f"assets/{mod_id}/models/{rel}.json#particle", owner, "a model with its own elements needs a particle texture")
        if isinstance(model.get("parent"), str):
            check_model(model["parent"], owner, depth + 1)

    def models_in(node: object) -> list[str]:
        found = []
        if isinstance(node, dict):
            for key, value in node.items():
                if key == "model" and isinstance(value, str):
                    found.append(value)
                else:
                    found += models_in(value)
        elif isinstance(node, list):
            for item in node:
                found += models_in(item)
        return found

    def check_refs(refs: list[str], name: str, kind: str, owner: str) -> None:
        for ref in refs:
            check_model(ref, owner)
        if refs and all(own(r) is None for r in refs) and name not in vanilla_ok:
            gap(f"assets/{mod_id}/textures/{kind}/{name}.png", owner,
                "placeholder: drawn only with vanilla models (or list it in asset-map.json vanilla_ok)")

    def check_item_definition(name: str, owner: str) -> None:
        path = assets / "items" / f"{name}.json"
        if not path.is_file():
            gap(f"assets/{mod_id}/items/{name}.json", owner, "item model definition (required since 1.21.4)")
            return
        check_refs(models_in(load(path)), name, "item", owner)

    lang = load(assets / "lang" / "en_us.json")
    for block in sorted((data / "block").glob("*.json")) if (data / "block").is_dir() else []:
        name, owner = block.stem, f"{mod_id}:{block.stem}"
        states = assets / "blockstates" / f"{name}.json"
        if not states.is_file():
            gap(f"assets/{mod_id}/blockstates/{name}.json", owner, "blockstate definition")
        else:
            check_refs(models_in(load(states)), name, "block", owner)
        if load(block).get("item", True) and (assets / "items" / f"{name}.json").is_file():
            # A block's item usually shows the block model: no separate placeholder gap for it.
            for ref in models_in(load(assets / "items" / f"{name}.json")):
                check_model(ref, owner)
        elif load(block).get("item", True):
            check_item_definition(name, owner)
        if f"block.{mod_id}.{name}" not in lang:
            gap(f"assets/{mod_id}/lang/en_us.json#block.{mod_id}.{name}", owner, "display name")
    for item in sorted((data / "item").glob("*.json")) if (data / "item").is_dir() else []:
        name, owner = item.stem, f"{mod_id}:{item.stem}"
        check_item_definition(name, owner)
        if f"item.{mod_id}.{name}" not in lang:
            gap(f"assets/{mod_id}/lang/en_us.json#item.{mod_id}.{name}", owner, "display name")
    # Every item and block item in one of the mod's creative tabs (without one, an item is only in search).
    in_tabs: set[str] = set()
    for tab in sorted((data / "creative_tab").glob("*.json")) if (data / "creative_tab").is_dir() else []:
        spec = load(tab)
        in_tabs |= {contract_check.tab_item(i) for i in spec.get("items", [])}
        title = spec.get("title", "")
        key = f"itemGroup.{mod_id}.{tab.stem}"
        if key not in lang and (not isinstance(title, str) or "." in title and title not in lang):
            gap(f"assets/{mod_id}/lang/en_us.json#{key}", f"{mod_id}:{tab.stem}", "creative tab title")
    # A few originals put an item in one of vanilla's tabs: the outline entry names it ("vanilla_tab"), and the hooks add it.
    outline = _ROOT / "planning" / "mods" / f"{mod_id}.features.json"
    hooks = _ROOT / "mods" / mod_id / "hooks" / "src"
    if outline.is_file() and any("fn edit_creative_mode_tab_contents" in f.read_text(encoding="utf-8")
                                 for f in hooks.rglob("*.rs")):
        entries = load(outline)
        in_tabs |= {f"{mod_id}:{e['id']}" for kind in ("blocks", "items") for e in entries.get(kind, [])
                    if str(e.get("vanilla_tab", "")).startswith("minecraft:")}
    tab_file = f"data/{mod_id}/horizon/creative_tab/{mod_id}.json"
    for kind in ("block", "item"):
        for f in sorted((data / kind).glob("*.json")) if (data / kind).is_dir() else []:
            if kind == "block" and not load(f).get("item", True):
                continue
            if f"{mod_id}:{f.stem}" not in in_tabs:
                gap(f"{tab_file}#{mod_id}:{f.stem}", f"{mod_id}:{f.stem}", "not in any creative tab of the mod")
    for effect in sorted((data / "mob_effect").glob("*.json")) if (data / "mob_effect").is_dir() else []:
        name, owner = effect.stem, f"{mod_id}:{effect.stem}"
        if not (assets / "textures" / "mob_effect" / f"{name}.png").is_file():
            gap(f"assets/{mod_id}/textures/mob_effect/{name}.png", owner, "effect icon")
        if f"effect.{mod_id}.{name}" not in lang:
            gap(f"assets/{mod_id}/lang/en_us.json#effect.{mod_id}.{name}", owner, "display name")
    for event, spec in load(assets / "sounds.json").items():
        for sound in spec.get("sounds", []) if isinstance(spec, dict) else []:
            ref = sound.get("name") if isinstance(sound, dict) else sound
            if isinstance(ref, str) and (rel := own(ref)) is not None and not (assets / "sounds" / f"{rel}.ogg").is_file():
                gap(f"assets/{mod_id}/sounds/{rel}.ogg", f"{mod_id}:{event}", "sound named by sounds.json")
    return gaps


def write_deterministic_zip(out_path: Path, entries: list[tuple[str, bytes]]) -> str:
    out_path.parent.mkdir(parents=True, exist_ok=True)
    partial = out_path.with_suffix(out_path.suffix + ".partial")
    with zipfile.ZipFile(partial, "w", compression=zipfile.ZIP_DEFLATED) as zf:
        for name, data in entries:
            info = zipfile.ZipInfo(filename=name, date_time=(1980, 1, 1, 0, 0, 0))
            info.compress_type = zipfile.ZIP_DEFLATED
            info.external_attr = 0o100644 << 16
            zf.writestr(info, data)
    partial.replace(out_path)
    return hashlib.sha256(out_path.read_bytes()).hexdigest()


def process_mod(mod_dir: Path, pack: bool) -> None:
    mod_id = mod_dir.name
    cargo_path = mod_dir / "Cargo.toml"
    if not cargo_path.is_file():
        raise ValidationError(f"missing {cargo_path}")
    cargo_toml = tomllib.loads(cargo_path.read_text(encoding="utf-8"))
    cargo_version = cargo_toml.get("package", {}).get("version")

    validate_registry_toml(mod_dir)
    try:
        pin = json.loads((mod_dir / "native" / "horizon-native.json").read_text(encoding="utf-8")).get("horizon")
    except (OSError, ValueError):
        pin = None
    manifest_text, content_manifest, content_files = validate_content_dir(mod_id, mod_dir / "content", pin)
    # 26.4.1 compiles a mod's hooks/ crate; the older mixin bundle in native/ is only for a mod that still has one.
    has_native = (mod_dir / "native").is_dir()
    if has_native:
        native_bytes, native_manifest, native_files = validate_native_dir(
            mod_id, mod_dir / "native", mod_dir / "src"
        )
    elif (mod_dir / "hooks" / "Cargo.toml").is_file():
        validate_crates(mod_dir)
        native_manifest = {"version": cargo_version, "hooks": "mod_api"}
        native_files = sorted((mod_dir / "hooks" / "src").rglob("*.rs"))
    else:
        raise ValidationError(f"{mod_id}: needs a hooks/ crate (26.4.1) or a native/ bundle")

    if (mod_dir / "hooks" / "src").is_dir():
        validate_registrations(mod_dir)
        for path in sorted((mod_dir / "hooks" / "src").rglob("*.rs")):
            for line, colour in invisible_lines(path.read_text(encoding="utf-8")):
                print(f"[WARN] {path}:{line}: a tooltip line in {colour} is invisible: the top byte is its opacity, "
                      f"so an opaque grey is 0xFFAA_AAAA")

    if not (cargo_version == content_manifest["version"] == native_manifest["version"]):
        raise ValidationError(
            f"{mod_id}: version mismatch across Cargo.toml ({cargo_version}), "
            f"content/horizon-mod.toml ({content_manifest['version']}), "
            f"and native/horizon-native.json ({native_manifest['version']})"
        )

    print(
        f"[OK] Validated {mod_id} v{cargo_version} "
        f"(content files: {len(content_files)}, native sources: {len(native_files)}, "
        f"hooks API: {native_manifest.get('hooks')})"
    )

    if pack:
        out_dir = TARGET_ROOT / "mods" / mod_id / "horizon-mod"
        hmod_path = out_dir / f"{mod_id}.hmod"
        hmod_entries = [("horizon-mod.toml", manifest_text.encode("utf-8")), *content_files]
        hmod_sha = write_deterministic_zip(hmod_path, hmod_entries)
        print(f"     -> Built {hmod_path} ({hmod_path.stat().st_size} bytes, sha256={hmod_sha[:16]}...)")

        if not has_native:
            print(f"[NOTE] {hmod_path.name} has {mod_id}'s content only, and there is no .hnmod: its code is in hooks/. "
                  f"The package with the code: make package-mod MOD={mod_id} -> target/package/{mod_id}")
            return
        hnmod_path = out_dir / f"{mod_id}.hnmod"
        hnmod_entries = [("horizon-native.json", native_bytes), *native_files]
        hnmod_sha = write_deterministic_zip(hnmod_path, hnmod_entries)
        print(f"     -> Built {hnmod_path} ({hnmod_path.stat().st_size} bytes, sha256={hnmod_sha[:16]}...)")


def main() -> int:
    parser = argparse.ArgumentParser(description="Validate and package Rekkit mods (.hmod + .hnmod).")
    parser.add_argument("--mod", help="Specific mod ID under ./mods/ to process (default: all)")
    parser.add_argument("--check-only", action="store_true", help="Only validate manifests and files")
    parser.add_argument("--complete", action="store_true",
                        help="Also fail when an asset 26.4.1 needs is missing (the New assets step's check)")
    parser.add_argument("--gaps", action="store_true",
                        help="Print the missing assets as JSON (exit 1 if any) and nothing else")
    args = parser.parse_args()

    mods_root = Path("mods")
    if args.mod:
        mod_dirs = [mods_root / args.mod]
    else:
        mod_dirs = sorted(p for p in mods_root.iterdir() if p.is_dir() and (p / "Cargo.toml").is_file())

    if not mod_dirs:
        print("No mods found under ./mods/", file=sys.stderr)
        return 1

    if args.gaps:
        found = [{"mod": d.name, **g} for d in mod_dirs for g in asset_gaps(d)]
        print(json.dumps(found, indent=2))
        return 1 if found else 0

    try:
        for mod_dir in mod_dirs:
            process_mod(mod_dir, pack=not args.check_only)
            if args.complete and (found := asset_gaps(mod_dir)):
                listed = "\n".join(f"  {g['path']} ({g['for']}: {g['why']})" for g in found)
                raise ValidationError(f"{mod_dir.name}: {len(found)} asset(s) missing:\n{listed}")
            if args.complete and mod_dir.name != "example_mod" and (found := contract_check.check(mod_dir.name)):
                listed = "\n".join(f"  {p['for']}: [{p['kind']} -> {p['owner']}] {p['why']}" for p in found[:60])
                more = f"\n  ... and {len(found) - 60} more (make contract-check MOD={mod_dir.name})" if len(found) > 60 else ""
                raise ValidationError(f"{mod_dir.name}: {len(found)} difference(s) from the original (its contract):\n{listed}{more}")
    except ValidationError as exc:
        print(f"[ERROR] {exc}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
>>>>>>> 6ccf0edea45b27c5e63b0b3263f44ea5c1152819
