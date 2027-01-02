use ex::blocks::unstable;
use mod_api::*;
use rekkit_hooks::Game;
use rekkit_hooks::bridge;

pub const ID: &str = "mystcraft:decay_block";
const KIND: &str = "mystcraft_kind";

pub fn with_kind(stack: &mut ItemStack, kind: u8) {
    let mut data = bridge::custom_data(stack);
    data.insert(KIND.to_owned(), kind.to_string());
    bridge::set_custom_data(stack, &data, None);
}

pub fn kind(stack: &ItemStack) -> u8 {
    bridge::custom_data(stack)
        .remove(KIND)
        .and_then(|value| value.parse().ok())
        .unwrap_or(0)
}

struct Named;

#[mod_api::horizon_part]
impl ItemPart for Named {
    fn item_name(&self, _: &dyn Host, event: &mut ItemNameEvent<'_>) {
        let label = unstable::kind_name(kind(event.stack));
        *event.name = Some(Text::literal(format!("Decay Block ({label})")));
    }
}

struct Place;

#[mod_api::horizon_part]
impl ItemPart for Place {
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        let clicked = event.pos;
        let beside = [
            clicked[0] + event.face[0],
            clicked[1] + event.face[1],
            clicked[2] + event.face[2],
        ];
        let target = if game.native_block(beside) == "minecraft:air" {
            beside
        } else {
            clicked
        };
        if game.native_block(target) != "minecraft:air" {
            return None;
        }
        let low = target.map(f64::from);
        let high = low.map(|c| c + 1.0);
        if game
            .level
            .entities_in(&*game.host, low, high)
            .is_some_and(|found| !found.is_empty())
        {
            return None;
        }
        let state_kind = kind(event.stack).to_string();
        if !game.set_block_with(target, unstable::DECAY_BLOCK, &[("kind", &state_kind)]) {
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
    r.item_part(item, Named);
    r.item_part(item, Place);
}
