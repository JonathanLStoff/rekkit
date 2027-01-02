use mod_api::*;
use std::sync::Arc;

pub const ITEM_TINT: &str = "twilight_forust:leaf_colour";

const PLAINS_GRASS: u32 = 0x91BD59;

const fn halved_mix(fixed: u32) -> u32 {
    ((PLAINS_GRASS & 0xFEFEFE) + fixed) / 2
}

const fn pack(rgb: [i32; 3]) -> u32 {
    ((rgb[0] as u32) << 16) | ((rgb[1] as u32) << 8) | (rgb[2] as u32)
}

fn fold(fade: i32) -> i32 {
    if fade & 256 != 0 {
        255 - (fade & 255)
    } else {
        fade & 255
    }
}

struct Blend {
    from: [i32; 3],
    to: [i32; 3],
    k: [i32; 3],
}

impl Blend {
    fn colour(&self, pos: [i32; 3]) -> u32 {
        let fade = fold(self.k[0] * pos[0] + self.k[1] * pos[1] + self.k[2] * pos[2]);
        pack(std::array::from_fn(|i| {
            (self.from[i] * (255 - fade) + self.to[i] * fade) / 255
        }))
    }

    fn mean(&self) -> u32 {
        pack(std::array::from_fn(|i| (self.from[i] + self.to[i]) / 2))
    }
}

impl BlockTintSource for Blend {
    fn color(&self, _: &BlockState, _: &dyn BlockMetadata) -> u32 {
        self.mean()
    }

    fn color_in_world(
        &self,
        _: &BlockState,
        _: &dyn BlockMetadata,
        _: &dyn BlockAndTintGetter,
        pos: [i32; 3],
    ) -> u32 {
        self.colour(pos)
    }
}

struct Rainbow;

impl Rainbow {
    fn colour(pos: [i32; 3]) -> u32 {
        let [x, y, z] = pos;
        let red = fold(32 * x + 16 * y);
        let blue = fold(32 * y + 16 * z) ^ 255;
        let green = fold(16 * x + 32 * z);
        pack([red, blue, green])
    }
}

impl BlockTintSource for Rainbow {
    fn color(&self, _: &BlockState, _: &dyn BlockMetadata) -> u32 {
        0x7F7F7F
    }

    fn color_in_world(
        &self,
        _: &BlockState,
        _: &dyn BlockMetadata,
        _: &dyn BlockAndTintGetter,
        pos: [i32; 3],
    ) -> u32 {
        Self::colour(pos)
    }
}

fn blend(from: [i32; 3], to: [i32; 3], k: i32) -> TintLayer {
    TintLayer::Source(Arc::new(Blend {
        from,
        to,
        k: [k; 3],
    }))
}

pub fn tints(event: &mut RegisterBlockTintSourcesEvent<'_>) {
    let layers = [
        (
            "twilight_oak_leaves",
            TintLayer::Vanilla(VanillaTint::Grass),
        ),
        (
            "canopy_leaves",
            TintLayer::Vanilla(VanillaTint::Constant(halved_mix(4627046))),
        ),
        (
            "mangrove_leaves",
            TintLayer::Vanilla(VanillaTint::Constant(halved_mix(12641940))),
        ),
        ("rainbow_oak_leaves", TintLayer::Source(Arc::new(Rainbow))),
        ("timewood_leaves", blend([106, 156, 23], [251, 108, 27], 16)),
        (
            "transwood_leaves",
            blend([108, 204, 234], [96, 107, 121], 27),
        ),
        ("minewood_leaves", blend([252, 241, 68], [237, 172, 9], 31)),
        (
            "sortingwood_leaves",
            TintLayer::Vanilla(VanillaTint::Constant(3558403)),
        ),
        ("fiddlehead", TintLayer::Vanilla(VanillaTint::Grass)),
    ];
    for (name, layer) in layers {
        event
            .sources
            .register(vec![layer], vec![format!("twilight_forust:{name}")]);
    }
}

pub fn register_items(event: &mut RegisterItemTintSourcesEvent<'_>) {
    event.sources.push(ITEM_TINT.into());
}

pub fn item_tint(event: &mut ItemTintSourceEvent<'_>) {
    if event.source != ITEM_TINT {
        return;
    }
    let Some(Tag::Int(rgb)) = event.config.get("default") else {
        return;
    };
    event.color = 0xFF00_0000 | (*rgb as u32);
}
