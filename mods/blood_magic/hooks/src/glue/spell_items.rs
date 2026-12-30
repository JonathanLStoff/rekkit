use std::collections::HashMap;
use std::sync::Once;

use blood_magic::spell::chain::{Chain, Paradigm};
use blood_magic::spell::crystal::total_cost;
use blood_magic::spell::effect::{Element, Modifier, SpellEffect};
use blood_magic::spell::paradigm;
use blood_magic::spell::simple::FIZZ;
use blood_magic::world::{Budget, Owner, Pos, World};
use mod_api::*;
use rekkit_hooks::Game;
use rekkit_hooks::bridge;

use super::{acts, network, projectile, simple, spell, tool};

const NAMESPACE: &str = "blood_magic:";
const COMPLEX: &str = "blood_magic:complex_spell_crystal";
const UNBOUND: &str = "blood_magic:unbound_crystal";
const SPELL_TABLE: &str = "blood_magic:spell_table";

pub(super) struct Link {
    pos: Pos,
    dimension: String,
}

pub(super) fn link_of(stack: &ItemStack) -> Option<Link> {
    let data = bridge::custom_data(stack);
    let coord = |key: &str| data.get(key)?.parse::<i32>().ok();
    Some(Link {
        pos: [coord("xCoord")?, coord("yCoord")?, coord("zCoord")?],
        dimension: data.get("dimensionId")?.clone(),
    })
}

fn write_link(game: &mut Game<'_>, stack: &ItemStack, pos: Pos) {
    let mut stack = stack.clone();
    let [x, y, z] = pos;
    let entries = HashMap::from([
        ("xCoord".to_owned(), x.to_string()),
        ("yCoord".to_owned(), y.to_string()),
        ("zCoord".to_owned(), z.to_string()),
        (
            "dimensionId".to_owned(),
            game.level.dimension_id().to_string(),
        ),
    ]);
    bridge::set_custom_data(&mut stack, &entries, None);
    let held = game.stack(&stack);
    game.set_held(&held);
}

pub(super) fn at_link<R>(
    game: &mut Game<'_>,
    link: &Link,
    read: impl FnOnce(&mut Game<'_>, Pos) -> Option<R>,
) -> Option<R> {
    let there = game.host.level(&link.dimension)?;
    let here = std::mem::replace(&mut game.level, there);
    spell::load(game, link.pos);
    let out = read(game, link.pos);
    game.level = here;
    out
}

pub(super) fn fizz(game: &mut Game<'_>) {
    let Some(at) = game.feet() else {
        return;
    };
    let level = game.level;
    let roll = level.with_random(game.host, |random| random.next_float());
    let pitch = 0.4 / (roll.unwrap_or_default() * 0.4 + 0.8);
    game.play_sound(FIZZ, at, 0.5, pitch);
}

pub(super) fn link_paradigm(game: &mut Game<'_>, pos: Pos, held: Option<&ItemStack>) -> bool {
    let Some(stack) = held else {
        return false;
    };
    if game.item_id(stack.item()) != COMPLEX || spell::paradigm_at(game, pos).is_none() {
        return false;
    }
    write_link(game, stack, pos);
    true
}

struct SpellTable;

#[mod_api::horizon_part]
impl BlockPart for SpellTable {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let pos = event.click.pos;
        let mut game = Game::new(host)?.with_player(event.click.player, event.click.stack);
        let stack = event.click.stack?;
        if game.is_sneaking() || game.item_id(stack.item()) != UNBOUND {
            return None;
        }
        write_link(&mut game, stack, pos);
        game.answer()
    }
}

struct Crystal;

#[mod_api::horizon_part]
impl ItemPart for Crystal {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let name = host
            .player(event.player)
            .and_then(|player| player.name(&*host))
            .unwrap_or_default();
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));

        if game.answered() {
            return None;
        }
        let item = game.item_id(event.stack.item());
        let mut stack = event.stack.clone();

        let fresh = network::owner_of(&stack).is_none();
        if !network::bind(&mut stack, &item, Owner(event.player), &name, true) {
            return None;
        }
        if fresh {
            let held = game.stack(&stack);
            game.set_held(&held);
        }
        let owner = network::owner_of(&stack)?.owner;
        if game.is_sneaking() {
            return None;
        }

        let link = link_of(&stack)?;
        let ran = if item == UNBOUND {
            let found = at_link(&mut game, &link, |game, pos| {
                (game.native_block(pos) == SPELL_TABLE).then(|| simple::linked(game, pos))
            })?;
            found.is_some_and(|spell| simple::cast(&mut game, owner, spell))
        } else {
            let (paradigm, chain) = at_link(&mut game, &link, spell::walk)?;
            cast(&mut game, owner, paradigm, &chain)
        };
        fizz(&mut game);
        ran.then_some(InteractionResult::Success)
    }
}

fn cast(game: &mut Game<'_>, owner: Owner, paradigm: Paradigm, chain: &Chain) -> bool {

    if matches!(paradigm, Paradigm::Tool) {
        return false;
    }
    let cost = total_cost(paradigm, &chain.buffer);
    if !network::charge(game, owner, cost) {
        return false;
    }
    run_effects(game, paradigm, &chain.buffer);
    true
}

fn run_effects(game: &mut Game<'_>, paradigm: Paradigm, effects: &[SpellEffect]) {
    let Some(caster) = tool::caster_of(game) else {
        return;
    };
    if matches!(paradigm, Paradigm::Projectile) {
        projectile::launch(&mut *game.host, game.level, &caster, effects);
        return;
    }
    let tick = game.game_time() as u64;
    let mut budget = Budget::default();
    for effect in paradigm::cast_order(paradigm, effects) {
        let (found, acts) = {
            let mut view = acts::view(&mut *game.host, game.level);
            let mut world = World::new(&mut view, &mut budget, tick);
            let found = paradigm::run(&effect, paradigm, &caster, &mut world);
            (found, world.finish())
        };
        let left = acts::carry_out(&mut *game.host, game.level, acts);
        if !left.is_empty() {
            log::error!(
                "{NAMESPACE}complex_spell_crystal: {} {paradigm:?} acts were not carried out",
                left.len()
            );
        }
        if !found {
            log_missing(paradigm, effect.element, effect.modifier);
        }
    }
}

fn log_missing(paradigm: Paradigm, element: Element, modifier: Modifier) {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        log::error!(
            "{NAMESPACE}{paradigm:?} cast: {element:?} {modifier:?} has no impact; that effect did nothing"
        );
    });
}

pub fn register(r: &mut dyn Registrar) {
    for id in [COMPLEX, UNBOUND] {
        let key = r.item_key(id);
        r.item_part(key, Crystal);
    }
    let table = r.block_key(SPELL_TABLE);
    r.block_part(table, SpellTable);
}
