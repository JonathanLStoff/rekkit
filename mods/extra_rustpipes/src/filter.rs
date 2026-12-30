use rekkit_core::inventory::ItemStack;
use rekkit_core::pipe::mj::Config;

pub const SLOTS: usize = 9;

pub const POWER: Config = Config {
    loss: 64.0,
    loss_every: 1,
    ..Config::new(1.0, 64.0, 1.0, 64.0)
};

pub const LATENCY: i64 = 50;

pub fn lets(
    filters: &[Option<ItemStack>],
    exclude: bool,
    stack: &ItemStack,
    same_kind: impl Fn(&ItemStack, &ItemStack) -> bool,
) -> bool {
    let mut listed = filters.iter().flatten();
    listed.any(|filter| filter.item_id == stack.item_id && same_kind(filter, stack)) != exclude
}
