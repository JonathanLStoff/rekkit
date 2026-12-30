use charging_rustbench::Bench;
use mod_api::*;
use rekkit_hooks::Game;
use rekkit_hooks::eu_machine::wrench::ELECTRIC;

pub fn right_click_block(side: HostSide, event: &mut RightClickBlockEvent<'_>) {
    let opens = match side {
        HostSide::Server(host) => on_server(host, event.click),
        HostSide::Client(host) => on_client(host, event.click),
    };
    if opens == Some(true) {
        *event.use_block = TriState::True;
    }
}

fn on_server(host: &mut dyn ServerHost, click: &BlockClick<'_>) -> Option<bool> {
    let block = Game::new(host)?.native_block(click.pos);
    let host = &*host;
    let living = host.living(host.acting_player()?.entity())?;
    let hands = [EquipmentSlot::MainHand, EquipmentSlot::OffHand];
    let held = hands.map(|slot| living.equipment(host, slot));
    Some(opens(host, &block, &held))
}

fn on_client(host: &dyn ClientHost, click: &BlockClick<'_>) -> Option<bool> {
    let held = [Hand::Main, Hand::Off].map(|hand| host.local_held_stack(hand));
    let level = host.client_session().client_level()?;
    let block = level.block_state(host, click.pos)?.block().id(host);
    Some(opens(host, &block, &held))
}

fn opens(host: &dyn Host, block: &str, held: &[Option<ItemStack>]) -> bool {
    let kept = |stack: &ItemStack| {
        let item = stack.item();
        host.item_block(item).is_some() || item.id(host) == ELECTRIC
    };
    Bench::from_id(block).is_some() && !held.iter().flatten().any(kept)
}
