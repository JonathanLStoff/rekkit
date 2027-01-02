use mod_api::*;
use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::Instant;

const FACINGS: [&str; 6] = ["down", "up", "north", "south", "west", "east"];
const TNT: &str = "minecraft:tnt";
const FLASH: &str = "minecraft:white_stained_glass";
const TICKS: f32 = 20.0;
const FORGET: f32 = 600.0;

#[derive(PayloadCodec)]
struct Lit {
    entity: i32,
    block: String,
    facing: u8,
    fuse: i32,
}

struct Shown {
    block: BlockKey,
    facing: &'static str,
    fuse: f32,
    since: Instant,
}

impl Shown {
    fn left(&self) -> f32 {
        self.fuse - self.since.elapsed().as_secs_f32() * TICKS
    }
}

static TO_CLIENT: OnceLock<ToClient<Lit>> = OnceLock::new();
static BLOCKS: OnceLock<HashMap<String, BlockKey>> = OnceLock::new();
static GLASS: OnceLock<BlockKey> = OnceLock::new();
static SHOWN: Mutex<Option<HashMap<u32, Shown>>> = Mutex::new(None);

fn shown() -> MutexGuard<'static, Option<HashMap<u32, Shown>>> {
    SHOWN.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn register(r: &mut dyn Registrar, payload: &str, ids: impl IntoIterator<Item = String>) {
    let blocks = ids.into_iter().map(|id| {
        let key = r.block_key(&id);
        (id, key)
    });
    let _ = BLOCKS.set(blocks.collect());
    let _ = GLASS.set(r.block_key(FLASH));
    let mut payloads = r.payload_handlers();
    let mut version = payloads.registrar("1");
    let to_client = version.play_to_client_typed::<Lit>(PayloadId(payload.into()), |lit, _| {
        receive(lit);
        Ok(())
    });
    let _ = TO_CLIENT.set(to_client);
}

fn receive(lit: Lit) {
    let Some(&block) = BLOCKS.get().and_then(|blocks| blocks.get(&lit.block)) else {
        return;
    };
    let mut held = shown();
    let known = held.get_or_insert_default();
    known.retain(|_, shown| shown.left() > -FORGET);
    known.insert(
        lit.entity as u32,
        Shown {
            block,
            facing: FACINGS.get(usize::from(lit.facing)).unwrap_or(&"north"),
            fuse: lit.fuse as f32,
            since: Instant::now(),
        },
    );
}

pub fn forget() {
    *shown() = None;
}

pub fn tell(host: &mut dyn ServerHost, entity: u32, block: &str, facing: u8, fuse: u32) {
    let Some(to_client) = TO_CLIENT.get() else {
        return;
    };
    let lit = Lit {
        entity: entity as i32,
        block: block.to_string(),
        facing,
        fuse: fuse as i32,
    };
    let here = host.dimension().to_string();
    for player in host.players().server_players() {
        let near = player
            .level(&*host)
            .is_some_and(|level| level.dimension_id() == here);
        if near {
            let _ = to_client.send(host, player, &lit);
        }
    }
}

pub fn draw(event: &mut RenderNonLivingPreEvent<'_>) -> bool {
    if event.kind != TNT {
        return false;
    }
    let held = shown();
    let Some(lit) = held.as_ref().and_then(|known| known.get(&event.entity.id)) else {
        return false;
    };
    let left = lit.left() + 1.0;
    let swell = (1.0 - left / 10.0).clamp(0.0, 1.0).powi(4);
    let size = 1.0 + swell * 0.3;
    let draw = &mut *event.draw;
    draw.push();
    draw.translate([0.0, 0.5, 0.0]);
    draw.scale([size; 3]);
    draw.push();
    draw.translate([-0.5; 3]);
    let drawn = draw.block(lit.block, &[("facing", lit.facing)]) || draw.block(lit.block, &[]);
    draw.pop();
    let flash = left >= 0.0 && (left / 5.0) as i32 % 2 == 0;
    if let Some(&glass) = GLASS.get().filter(|_| drawn && flash) {
        draw.scale([1.004; 3]);
        draw.translate([-0.5; 3]);
        draw.block(glass, &[]);
    }
    draw.pop();
    drawn
}
