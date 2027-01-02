# Releasing a mod

Every mod is released on its own, never bundled: the GitHub release `<id>-<version>` with one `.hmod` (the content and the `hooks/` code, zipped from `target/package/<id>`) and its `.minisig` signature. [`.github/workflows/release-mods.yml`](../.github/workflows/release-mods.yml) makes it when a push to `main` carries a version of the mod that has no release yet. Agents never push, sign or publish: a person pushes (and approves the `mod-release` environment); the workflow does the rest.

## Pre-release or full release: the art decides

Rekkit's code is our own Rust, written from the spec and the original's behaviour, never pasted Java. The **art and sound are the original mod's** until we replace them, and we keep them only to test. So:

| The mod ships | Release | Horizon's registry |
|---|---|---|
| Any original texture or sound | **Pre-release**, notes say "Test build" and credit the original authors | Skips it: not listed, not installable from the launcher |
| Only our own art and sound | **Full release** | Reads it within the hour and publishes it (once the mod is listed) |

What counts, from `mods/<id>/asset-map.json`:

- Every `.png`, `.ogg` and `.wav` under `content/assets/` is **original** unless an entry with that `out` path says otherwise: `slices` and `copies` default to `"origin": "original"`, `generated` entries are `"origin": "generated"` (made by `make art`), and redrawn originals are `"origin": "derived"` once they are no longer the original's pixels.
- A file the map does not mention counts as original.
- `"credits"`: one line naming the original mod and its authors (for example `"RedPower 2 by Eloraam"`), quoted in every pre-release's notes.

Check a mod before a push: `python3 scripts/release_plan.py --mod <id>` prints `to release` or `to pre-release; N original asset(s)`.

## Going to a full release

A mod reaches a full release only through its **11 Own art** story (deferred until a person starts that pass):

1. Every original texture and sound is replaced: drawn in `mods/<id>/art/` and built with `make art MOD=<id>` (same size and palette rules as new art), or recorded/edited sound (`python scripts/qa/sounds.py <id>` edits them with atome; the Horizon pull request then says they are edited originals). Each replaced entry in `asset-map.json` becomes `generated` (or `derived`), and the original files are deleted. For screens: every screen under `textures/gui/` is drawn from its own layout (slots, bars and other sprites the hooks draw) in `mods/<id>/art/gui.json`, never one stock panel for several screens.
2. `python3 scripts/release_plan.py --mod <id>` shows 0 original assets; `make check-mods MOD=<id>` (with `--complete`) and the live harness still pass.
3. Commit (run `make version-sync` first: it moves the version past main's). The person pushes; the workflow publishes a full release.
4. Once per mod, a person lists it at [playhorizon.dev/mods/submit](https://playhorizon.dev/mods/submit) with this repository, its page and the key in `minisign.pub`. A Horizon reviewer reads it before it is published.

## Credit on Horizon

`scripts/publish_registry_pr.py` holds a new or update PR until all of this is on record:

- **Is the original MIT?** `mod_license.is_mit` asks GitHub for the licence of the original's repository. No repository means not MIT. An MIT original passes.
- **Are model shapes copied from the original?** That is fine once the textures have been through drawing kit version 3 (`working` in `planning/asset-versions.json`). `"shapes_ok": true` in `planning/mod-credits.json` is the human's own yes to a mod whose art is new without the kit. Until then the `"copied"` line in `planning/mod-credits.json` holds the mod; after that the pull request names it. Translated code does not count.
- **Did Horizon accept the mod already?** It keeps the textures and sounds it was accepted with: no art tool repaints it, and original art does not hold its updates. The credit is still required.
- **If it is not MIT and not accepted yet**, every image and sound must be replaced or edited (`release_plan.original_assets` is empty, and the texture check finds no near copy), and its makers must be in `planning/mod-credits.json`. Permission is not checked here: authors are asked after the pull request is opened.
- **The credit**: the page links the original (added from `mod-credits.json` when missing, on updates too). A ported mod ships the licence text as `LICENSE.txt` and the original's copyright lines in `NOTICE`; both go into the `.hmod`.
- **The build proof**: `<id>-<version>.hmod.proof.txt`, which names the file's SHA-256. The release workflow makes it by building the package with Horizon's launcher before it signs anything; a package that does not build is never signed, uploaded or sent to Horizon.

Until then, test builds live on the repository's GitHub releases page as pre-releases.
