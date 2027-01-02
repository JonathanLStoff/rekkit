use mod_api::*;
use rekkit_hooks::Game;

pub const ID: &str = "mystcraft:writing_desk_item";
const BLOCK: &str = "mystcraft:writing_desk";

pub fn facing(yaw: f32) -> &'static str {
    match ((yaw.rem_euclid(360.0) + 45.0) / 90.0) as u8 % 4 {
        0 => "south",
        1 => "west",
        2 => "north",
        _ => "east",
    }
}

pub fn step(facing: &str) -> [i32; 3] {
    match facing {
        "north" => [0, 0, -1],
        "south" => [0, 0, 1],
        "west" => [-1, 0, 0],
        _ => [1, 0, 0],
    }
}

pub fn halves(pos: [i32; 3], facing: &str) -> ([i32; 3], [i32; 3]) {
    let d = step(facing);
    (pos, [pos[0] + d[0], pos[1], pos[2] + d[2]])
}

pub fn place(
    pos: [i32; 3],
    facing: &str,
    free: impl Fn([i32; 3]) -> bool,
) -> Option<([i32; 3], [i32; 3])> {
    let (foot, head) = halves(pos, facing);
    (free(foot) && free(head)).then_some((foot, head))
}

pub struct Place;

#[mod_api::horizon_part]
impl ItemPart for Place {
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        if !game.stack(event.stack).item.starts_with("mystcraft:") {
            return None;
        }
        let yaw = game.look()?[0];
        let above = [event.pos[0], event.pos[1] + 1, event.pos[2]];
        let facing = facing(yaw);
        let (foot, head) = place(above, facing, |p| game.native_block(p) == "minecraft:air")?;
        let placed = game.set_block_with(foot, BLOCK, &[("facing", facing), ("part", "foot")])
            && game.set_block_with(head, BLOCK, &[("facing", facing), ("part", "head")]);
        if !placed {
            return None;
        }
        if !game.is_creative() {
            let mut left = game.stack(event.stack);
            left.count = left.count.saturating_sub(1);
            game.set_held(&left);
        }
        Some(InteractionResult::Success)
    }
}

pub fn register(r: &mut dyn Registrar) {
    let item = r.item_key(ID);
    r.item_part(item, Place);
}
