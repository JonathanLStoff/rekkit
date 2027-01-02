use mod_api::*;

const RADIUS: i32 = 2;
const TOP_LIMIT: i32 = 124;

pub fn platform(host: &mut dyn ServerHost, level: LevelRef, link: [f64; 3]) -> [f64; 3] {
    let (Some(stone), Some(air)) = (
        host.block_state_id("minecraft:stone"),
        host.block_state_id("minecraft:air"),
    ) else {
        return link;
    };
    let cx = (link[0].floor() as i32).clamp(-30_000_000, 30_000_000);
    let cz = (link[2].floor() as i32).clamp(-30_000_000, 30_000_000);
    let floor = (link[1].floor() as i32).clamp(1, TOP_LIMIT);
    for dx in -RADIUS..=RADIUS {
        for dz in -RADIUS..=RADIUS {
            let (x, z) = (cx + dx, cz + dz);
            let _ = level.set_block(host, [x, floor - 1, z], stone, BlockUpdateFlags::CLIENTS);
            for dy in 0..4 {
                let _ = level.set_block(host, [x, floor + dy, z], air, BlockUpdateFlags::CLIENTS);
            }
        }
    }
    [f64::from(cx) + 0.5, f64::from(floor), f64::from(cz) + 0.5]
}
