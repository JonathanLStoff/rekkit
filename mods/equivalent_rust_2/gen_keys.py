"""The names of the keys the hooks register (hooks/src/glue/charged.rs), as the controls screen shows them."""

from gen_lib import ASSETS, MOD, merge

KEYS = {"charge": "Charge Item", "toggle": "Toggle Active", "release": "Release Charge", "extra": "Extra Function"}

if __name__ == "__main__":
    names = {f"key.{MOD}.{key}": title for key, title in KEYS.items()}
    names[f"key.categories.{MOD}"] = "Equivalent Rust 2"
    merge(ASSETS / "lang/en_us.json", lambda lang: lang.update(names))
