# Build output for the open Horizon PRs

The reviewer's rule: paste the `native-build` output for the package you submit. Each new `.hmod` needs new output, for that exact SHA-256.

New PRs: the release gate (branch `fix/release-build-proof`) adds the output by itself and holds a PR without it, once it is merged.

- [x] Rusty Nether Ores, horizon-mods 4434: added for `a98a3b10`.
- [ ] Compact SolRust, 4683: the 0.1.0 file does not build. Release 0.1.1, then add its output.
- [ ] Oxidized Chests, 4685: the 0.1.0 file does not build. Release 0.1.1, then add its output.
- [ ] RustyBiomes XL, 4686: release 0.1.1 with the notices in the package, then add its output.
- [ ] Oxidized Shards, 4433: after the new textures, add the output for the new file.
- [ ] GravRust Gun, 4432: after the new textures and models, add the output for the new file.
- [ ] Equivalent Rust 2, 4503: has output for 0.1.2. Replace it when the fixed file is released.
- [ ] InrustrialCraft 2, 4504: has output for 0.1.3. Replace it when the fixed file is released.
