use ex::mobs::{BLUE, KING};
use mod_api::*;
use rekkit_hooks::Game;

const TITLE_ICON: &str = "tconstruct:title_icon";
const TITLE_ICON_KING: &str = "tconstruct:title_icon_king";

#[derive(Clone, Copy)]
struct Summon;

#[mod_api::horizon_part]
impl ItemPart for Summon {
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        let kind = if game.item_id(event.stack.item()) == TITLE_ICON {
            BLUE
        } else if game.item_id(event.stack.item()) == TITLE_ICON_KING {
            KING
        } else {
            return None;
        };
        let at: [i32; 3] = std::array::from_fn(|i| event.pos[i] + event.face[i]);
        let centre = [
            f64::from(at[0]) + 0.5,
            f64::from(at[1]),
            f64::from(at[2]) + 0.5,
        ];
        let dimension = game.host.dimension();
        game.host
            .summon(dimension, kind, centre, Compound::default())?;
        if !game.is_creative() {
            game.consume_held();
        }
        game.answer()
    }
}

pub fn register(r: &mut dyn Registrar) {
    let key = r.item_key(TITLE_ICON);
    r.item_part(key, Summon);
    let king = r.item_key(TITLE_ICON_KING);
    r.item_part(king, Summon);
}
