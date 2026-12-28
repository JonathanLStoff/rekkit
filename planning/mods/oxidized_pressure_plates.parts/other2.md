### Start-up
`ObsidiPlates`: `preInit` reads the settings and makes the block, `load` registers the renderer (`ClientProxy`), `modsLoaded` adds the 14 recipes. No event handler, tick handler, packet, key, command or sound of its own.

### Renderer
`MultiPressurePlateRenderer`: draws the six faces of the block's bounds with vanilla's face shading and no ambient occlusion, at the shroud's alpha when shrouded; faces hidden by a full neighbour are left out. Its grass branch never applies to these textures. In the port: plain block models and the derived textures.

### Not ported
`OPLog` (log), `Version` and `Util` (version text, texture path helpers; the mod has no texture): nothing a player sees. The `shroudAlpha` setting: a constant (2.5).
