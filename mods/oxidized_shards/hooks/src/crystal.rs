//! The soul crystal's look: one tilted cube drawn three times, bobbing, turning and pulsing pink.

use mod_api::*;
use std::sync::Arc;

const ID: &str = "oxidized_shards:soul_crystal";
const TEXTURE: &str = "oxidized_shards:entity/soul_crystal";
/// The cube alone, untilted, as a resource model: what the item is drawn from.
const ITEM_CUBE: &str = "oxidized_shards:item/soul_crystal_cube";
/// The cube's turn about x and about z, in radians: the original's 0.7071.
const TILT: f32 = std::f32::consts::FRAC_1_SQRT_2;

/// Attaches this module's parts.
pub fn register(r: &mut dyn Registrar) {
    let entity = r
        .block_entity_type("soul_crystal")
        .blocks(&["soul_crystal"])
        .build();
    if let Err(error) = r.block_entity_part(&entity, Crystal { model: model() }) {
        log::error!("{ID}: {error:?}");
    }
}

/// The special item model types the mod draws.
pub fn register_special_model_renderer(
    _: &RegistrationContext,
    event: &mut RegisterSpecialModelRendererEvent<'_>,
) {
    event
        .renderers
        .register(ID.to_owned(), Arc::new(CrystalItem));
}

/// Not mirrored: the original asks for that only after its cube is built, which changes nothing.
fn model() -> ModelPart {
    let mut mesh = MeshDefinition::new();
    let root = mesh.root();
    let cube = CubeListBuilder::create()
        .tex_offs(0, 0)
        .add_box([-16.0, -16.0, 0.0], [16.0; 3]);
    mesh.add_or_replace_child(root, "crystal", cube, PartPose::offset(0.0, 32.0, 0.0));
    let mut model = LayerDefinition::create(mesh, 64, 32).bake_root();
    if let Some(crystal) = model.get_child_mut("crystal") {
        crystal.x_rot = TILT;
        crystal.z_rot = TILT;
    }
    model
}

/// `java.util.Random`, as far as the crystal needs it.
struct JavaRandom(u64);

impl JavaRandom {
    const MULTIPLIER: u64 = 0x5_DEEC_E66D;
    const MASK: u64 = (1 << 48) - 1;

    fn new(seed: i64) -> Self {
        Self((seed as u64 ^ Self::MULTIPLIER) & Self::MASK)
    }

    /// The generator's next `bits` bits, 31 at most.
    fn next(&mut self, bits: u32) -> i32 {
        self.0 = self.0.wrapping_mul(Self::MULTIPLIER).wrapping_add(0xB) & Self::MASK;
        (self.0 >> (48 - bits)) as i32
    }

    /// 0 to `bound` - 1, for a bound that is not a power of two.
    fn next_int(&mut self, bound: i32) -> i32 {
        loop {
            let bits = self.next(31);
            let value = bits % bound;
            // The last, incomplete run of `bound` numbers is drawn again.
            if bits.checked_add(bound - 1 - value).is_some() {
                return value;
            }
        }
    }

    fn next_float(&mut self) -> f32 {
        self.next(24) as f32 / (1 << 24) as f32
    }
}

/// How one of the three cubes is drawn.
#[derive(Debug, PartialEq)]
struct Layer {
    bob: f32,
    /// Degrees about y.
    turn: f32,
    scale: [f32; 3],
    /// 0xRRGGBB.
    tint: u32,
}

/// A sine wave of `time / pace`, in f64 so that an old world's time still moves smoothly.
fn wave(time: i64, pace: f64) -> f32 {
    (time as f64 / pace).sin() as f32
}

/// The cubes of the crystal at `pos` at `time` ticks.
fn layers([x, y, z]: [i32; 3], time: i64, partial: f32) -> [Layer; 3] {
    let seed = x.wrapping_mul(y).wrapping_add(z);
    let mut random = JavaRandom::new(seed.into());
    std::array::from_fn(|a| {
        let pulse = wave(time, 10.0 + a as f64) * 0.1;
        let channel = |base: f32| ((base + pulse).clamp(0.0, 1.0) * 255.0).round() as u32;
        let (strong, weak) = (channel(0.9), channel(0.2));
        // The random numbers come in this order: the turn, then the scale's x, y and z.
        let apart = (random.next_int(5) + 45) * a as i32;
        Layer {
            bob: wave(time, 14.0) * 0.066,
            turn: apart as f32 + partial + time.rem_euclid(360) as f32,
            scale: [(0.35, 0.05), (0.9, 0.1), (0.35, 0.05)]
                .map(|(least, more)| least + random.next_float() * more),
            tint: strong << 16 | weak << 8 | strong,
        }
    })
}

/// Where `layer` puts a point of the item's cube (0 to 1 each way), in blocks: the tilt and pivot
/// of [`model`], then the moves of `block_entity_submit`.
fn place(layer: &Layer, [x, y, z]: [f32; 3]) -> [f32; 3] {
    let (sin, cos) = TILT.sin_cos();
    let (x, y) = (x - 1.0, y - 1.0);
    let (y, z) = (y * cos - z * sin, y * sin + z * cos);
    let (x, y) = (x * cos - y * sin, x * sin + y * cos + 2.0);
    let [width, height, depth] = layer.scale;
    let (x, y, z) = (x * width, y * height, z * depth);
    let (sin, cos) = layer.turn.to_radians().sin_cos();
    [
        x * cos + z * sin + 0.5,
        y + layer.bob,
        z * cos - x * sin + 0.5,
    ]
}

/// [`place`] as a row-major 3x4 transform.
fn transform(layer: &Layer) -> [f32; 12] {
    let [ox, oy, oz] = place(layer, [0.0; 3]);
    let axis = |to: [f32; 3]| {
        let [x, y, z] = place(layer, to);
        [x - ox, y - oy, z - oz]
    };
    let [ax, ay, az] = axis([1.0, 0.0, 0.0]);
    let [bx, by, bz] = axis([0.0, 1.0, 0.0]);
    let [cx, cy, cz] = axis([0.0, 0.0, 1.0]);
    [ax, bx, cx, ox, ay, by, cy, oy, az, bz, cz, oz]
}

/// The least and the greatest corner of the box around all of `layers`.
fn bounds(layers: &[Layer]) -> [[f32; 3]; 2] {
    let mut least = [f32::INFINITY; 3];
    let mut most = [f32::NEG_INFINITY; 3];
    for layer in layers {
        for corner in 0..8 {
            let point = place(layer, [0, 1, 2].map(|axis| (corner >> axis & 1) as f32));
            for ((least, most), at) in least.iter_mut().zip(&mut most).zip(point) {
                *least = least.min(at);
                *most = most.max(at);
            }
        }
    }
    [least, most]
}

/// The crystal in a slot or a hand: one at the world's origin at time 0, standing still.
struct CrystalItem;

impl SpecialModelRenderer for CrystalItem {
    fn extract(
        &self,
        _: &dyn ClientHost,
        _: &ItemStack,
        _: &Tag,
    ) -> Result<Vec<SpecialModelPart>, String> {
        Ok(item_parts())
    }
}

/// The three cubes, moved so that the box around them is centred in the item's block.
fn item_parts() -> Vec<SpecialModelPart> {
    let layers = layers([0; 3], 0, 0.0);
    let [[x0, y0, z0], [x1, y1, z1]] = bounds(&layers);
    let to_middle = [(x0, x1), (y0, y1), (z0, z1)].map(|(a, b)| 0.5 - (a + b) / 2.0);
    layers
        .iter()
        .map(|layer| {
            SpecialModelPart::new(ITEM_CUBE)
                .with_transform(transform(layer))
                .translated(to_middle)
                .with_tints(vec![0xFF00_0000 | layer.tint])
        })
        .collect()
}

struct Crystal {
    model: ModelPart,
}

#[mod_api::horizon_part]
impl BlockPart for Crystal {}

#[mod_api::horizon_part]
impl BlockEntityPart for Crystal {
    /// It keeps nothing, but the client needs one to draw.
    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_submit(&self, _: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
        let draw = &mut *event.draw;
        for layer in layers(event.pos, draw.game_time(), draw.partial()) {
            draw.push();
            draw.translate([0.5, layer.bob, 0.5]);
            draw.rotate_about([0.0, 1.0, 0.0], layer.turn, [0.0; 3]);
            draw.scale(layer.scale);
            draw.model_part(&self.model, TEXTURE, layer.tint);
            draw.pop();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn random_is_javas() {
        // new Random(0): nextInt(5) is 0, and nextFloat is 0.73096776.
        assert_eq!(JavaRandom::new(0).next_int(5), 0);
        assert!((JavaRandom::new(0).next_float() - 0.730_967_76).abs() < 1e-6);
        // new Random(42).nextInt(10) is 0, then 3.
        let mut random = JavaRandom::new(42);
        assert_eq!([random.next_int(10), random.next_int(10)], [0, 3]);
    }

    #[test]
    fn layers_keep_their_look_and_turn_a_degree_a_tick() {
        let pos = [-120, 64, 7];
        let (now, next) = (layers(pos, 1000, 0.0), layers(pos, 1001, 0.0));
        for (a, (now, next)) in now.iter().zip(&next).enumerate() {
            assert_eq!(now.scale, next.scale);
            assert_eq!(next.turn - now.turn, 1.0);
            let apart = now.turn - 280.0;
            assert!((45.0 * a as f32..=49.0 * a as f32).contains(&apart));
            assert!((0.35..0.4).contains(&now.scale[0]));
            assert!((0.9..1.0).contains(&now.scale[1]));
            assert!((0.35..0.4).contains(&now.scale[2]));
        }
        assert_ne!(now, layers([5, 64, 7], 1000, 0.0));
    }

    #[test]
    fn layers_pulse_pink_at_their_own_pace() {
        let start = layers([0, 0, 0], 0, 0.0);
        assert!(start.iter().all(|layer| layer.tint == 0xE6_33E6));
        assert!(start.iter().all(|layer| layer.bob == 0.0));
        let [a, b, c] = layers([0, 0, 0], 40, 0.0).map(|layer| layer.tint);
        assert!(a != b && b != c && a != c);
    }

    #[test]
    fn the_item_is_three_pink_cubes_centred_in_its_block() {
        let parts = item_parts();
        assert_eq!(parts.len(), 3);
        let mut least = [f32::INFINITY; 3];
        let mut most = [f32::NEG_INFINITY; 3];
        for part in &parts {
            assert_eq!(part.tints, [0xFFE6_33E6]);
            for corner in 0..8 {
                let at = [0, 1, 2].map(|axis| (corner >> axis & 1) as f32);
                for row in 0..3 {
                    let m = &part.transform[row * 4..row * 4 + 4];
                    let to = m[0] * at[0] + m[1] * at[1] + m[2] * at[2] + m[3];
                    least[row] = least[row].min(to);
                    most[row] = most[row].max(to);
                }
            }
        }
        for row in 0..3 {
            assert!((least[row] + most[row] - 1.0).abs() < 1e-4);
        }
        // Taller than wide, and under two blocks, as the block is.
        let size = [0, 1, 2].map(|row| most[row] - least[row]);
        assert!(size[1] > size[0] && size[1] > size[2] && size[1] < 2.0);
    }

    #[test]
    fn the_cubes_pivot_stays_on_the_blocks_axis() {
        for layer in layers([3, 70, 9], 500, 0.5) {
            let [x, y, z] = place(&layer, [1.0, 1.0, 0.0]);
            assert!((x - 0.5).abs() < 1e-5 && (z - 0.5).abs() < 1e-5);
            assert!((y - layer.bob - 2.0 * layer.scale[1]).abs() < 1e-5);
        }
    }

    #[test]
    fn the_far_future_and_borders_do_not_overflow() {
        layers([i32::MAX, 319, i32::MAX], i64::MAX, 1.0);
        layers([i32::MIN, -64, i32::MIN], 0, 0.0);
    }
}
