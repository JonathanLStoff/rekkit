use mod_api::*;

pub const RADIUS: i32 = 2;
const TOP_LIMIT: i32 = 124;

pub fn platform(
    host: &mut dyn ServerHost,
    level: LevelRef,
    link: [f64; 3],
) -> Result<[f64; 3], String> {
    let stone = host
        .block_state_id("minecraft:stone")
        .ok_or("the stone block is unknown")?;
    let air = host
        .block_state_id("minecraft:air")
        .ok_or("the air block is unknown")?;
    let cx = (link[0].floor() as i32).clamp(-30_000_000, 30_000_000);
    let cz = (link[2].floor() as i32).clamp(-30_000_000, 30_000_000);
    let floor = (link[1].floor() as i32).clamp(1, TOP_LIMIT);
    for x in [cx - RADIUS, cx + RADIUS] {
        for z in [cz - RADIUS, cz + RADIUS] {
            if !level.load_chunk(host, [x >> 4, z >> 4]) {
                return Err(format!("the chunk at {x}, {z} is not loaded yet"));
            }
        }
    }
    for dx in -RADIUS..=RADIUS {
        for dz in -RADIUS..=RADIUS {
            let (x, z) = (cx + dx, cz + dz);
            if level
                .set_block(host, [x, floor - 1, z], stone, BlockUpdateFlags::CLIENTS)
                .is_err()
            {
                return Err(format!(
                    "the engine refused the platform block at {x}, {}, {z}",
                    floor - 1
                ));
            }
            for dy in 0..4 {
                let _ = level.set_block(host, [x, floor + dy, z], air, BlockUpdateFlags::CLIENTS);
            }
        }
    }
    if level.block_state(&*host, [cx, floor - 1, cz]) != Some(stone) {
        return Err(format!(
            "the platform block at {cx}, {}, {cz} reads back as another block",
            floor - 1
        ));
    }
    Ok([f64::from(cx) + 0.5, f64::from(floor), f64::from(cz) + 0.5])
}
