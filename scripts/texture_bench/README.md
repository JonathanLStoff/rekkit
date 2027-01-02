# Texture model benchmark

Runs three local image models over a pilot set of this repo's code-drawn textures on an 8 GB card and reports which
one produces accepted textures fastest.

Point `HF_HOME` and `TEXTURE_BENCH_OUT` at a drive with about 25 GB free.

```
uv venv <env> --python 3.12
uv pip install --python <env> -r scripts/texture_bench/requirements.txt --index-strategy unsafe-best-match
<env python> scripts/texture_bench/bench.py prep
<env python> scripts/texture_bench/bench.py all
```

`prep` writes `meta.csv`; edit its descriptions before running. `all` runs each configuration in its own process and
writes `telemetry.csv`, `recommended.json`, `sheet_items.png` and `sheet_blocks.png`.

One configuration: `bench.py run <solstice|flux|sdxl> [--batch N] [--tag NAME]`. See `bench.py run --help`.

- Solstice has no 16 px output head, so 16 px items are drawn at 32 px and halved.
- SDXL at 4 steps and strength 0.55 runs 2 denoising steps.
- Gate 2 uses SigLIP 2; its cosine floor starts at 0. Take `cosine_floor` from `recommended.json` for later runs.
- The models run third-party Python downloaded with them (Solstice, its text encoder, xpixel).
