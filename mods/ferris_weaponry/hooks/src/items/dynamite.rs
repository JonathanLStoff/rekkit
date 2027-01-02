use super::allowed;
use super::guns::{play, slot_of};
use crate::entities::cannon::rng;
use crate::entities::dynamite::throw_dynamite;
use crate::entities::projectile::{Puff, puff};
use ferris_weaponry::draw::{DynamiteClick, HeldFuse, burn_in_hand, click_dynamite};
use ferris_weaponry::flight::Fuse;
use ferris_weaponry::look;
use mod_api::*;
use rekkit_hooks::{Game, bridge};
use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

const DYNAMITE: &str = "ferris_weaponry:dynamite";
const FUSE: &str = "fuse";
const OFF_HAND: i32 = -106;
const OFF_HAND_SLOT: u32 = 40;
const MOST_TICKS_AWAY: u8 = 2;
const TIP_ANGLE: f64 = 23.0;

struct Lit {
    player: u128,
    mark: u64,
    left: u32,
    away: u8,
}

static LIT: Mutex<Vec<Lit>> = Mutex::new(Vec::new());

fn lit() -> MutexGuard<'static, Vec<Lit>> {
    LIT.lock().unwrap_or_else(PoisonError::into_inner)
}

fn is_marked(stack: &ItemStack) -> bool {
    bridge::custom_data(stack).contains_key(FUSE)
}

fn mark_of(stack: &ItemStack) -> Option<u64> {
    bridge::custom_data(stack).get(FUSE)?.parse().ok()
}

fn fuse_left(player: u128, stack: &ItemStack) -> Option<u32> {
    let mark = mark_of(stack)?;
    lit()
        .iter()
        .find(|fuse| fuse.player == player && fuse.mark == mark)
        .map(|fuse| fuse.left)
}

fn forget(player: u128, stack: &ItemStack) {
    if let Some(mark) = mark_of(stack) {
        lit().retain(|fuse| fuse.player != player || fuse.mark != mark);
    }
}

fn unmarked(stack: &ItemStack) -> ItemStack {
    let mut stack = stack.clone();
    bridge::remove_custom_data(&mut stack, FUSE);
    stack
}

fn light(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    hand: Hand,
    stack: &ItemStack,
    (left, mark): (u32, u64),
) -> bool {
    let mut stack = stack.clone();
    let entry = HashMap::from([(FUSE.to_string(), mark.to_string())]);
    bridge::set_custom_data(&mut stack, &entry, None);
    let set = LivingRef::new(player.entity()).set_equipment(host, slot_of(hand), Some(stack));
    if let Err(error) = set {
        log::error!("dynamite not lit: {error:?}");
        return false;
    }
    lit().push(Lit {
        player: player.uuid(),
        mark,
        left,
        away: 0,
    });
    true
}

fn throw(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    hand: Hand,
    stack: &ItemStack,
    fuse: Fuse,
) -> bool {
    let Some(thrown) = throw_dynamite(host, player.entity(), fuse) else {
        return false;
    };
    let rest = unmarked(stack);
    let rest = if player.is_creative(host) == Some(false) {
        rest.split(1).remainder
    } else {
        Some(rest)
    };
    let set = LivingRef::new(player.entity()).set_equipment(host, slot_of(hand), rest);
    if let Err(error) = set {
        log::error!("dynamite not thrown: {error:?}");
        thrown.discard(host);
        return false;
    }
    forget(player.uuid(), stack);
    true
}

fn click(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    hand: Hand,
    stack: &ItemStack,
) -> Option<InteractionResult> {
    let level = player.entity().level(host)?;
    let mut rng = rng(host, level);
    let done = match click_dynamite(fuse_left(player.uuid(), stack), &mut rng) {
        DynamiteClick::Lit { fuse, sound } => {
            let done = light(host, player, hand, stack, (fuse, rng.next_u64()));
            if done {
                play(host, player, sound);
            }
            done
        }
        DynamiteClick::Thrown(fuse) => throw(host, player, hand, stack, fuse),
    };
    Some(if done {
        InteractionResult::Consume
    } else {
        InteractionResult::Fail
    })
}

fn put_out(host: &mut dyn ServerHost, player: PlayerRef, slot: i32, stack: &ItemStack) {
    forget(player.uuid(), stack);
    let slot = if slot == OFF_HAND {
        OFF_HAND_SLOT
    } else {
        slot as u32
    };
    if let Err(error) = player.update_inventory_slot(host, slot, unmarked(stack)) {
        log::error!("dynamite that went out kept its fuse: {error:?}");
    }
}

fn smoke(host: &mut dyn ServerHost, level: LevelRef, holder: EntityRef) -> Option<()> {
    let eye = holder.eye_position(host)?;
    let [yaw, pitch] = holder.rotation(host)?.map(f64::from);
    let ahead = look(yaw + TIP_ANGLE, pitch);
    let tip = std::array::from_fn(|i| eye[i] + ahead[i]);
    puff(host, level, Puff::Smoke, tip, [0.0; 3]);
    Some(())
}

struct Stick;

#[mod_api::horizon_part]
impl ItemPart for Stick {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        if !allowed(DYNAMITE) {
            return None;
        }
        let HostSide::Server(host) = host else {
            return Some(InteractionResult::Consume);
        };
        let game = Game::new(host)?.with_player(event.player, None);
        if game.answered() {
            return None;
        }
        let player = game.host.player(event.player)?;
        click(game.host, player, event.hand, event.stack)
    }

    fn inventory_tick(&self, host: &mut dyn ServerHost, event: &mut InventoryTickEvent<'_>) {
        if !is_marked(event.stack) {
            return;
        }
        let Some(player) = host.acting_player() else {
            return;
        };
        let uuid = player.uuid();
        let Some(left) = fuse_left(uuid, event.stack).filter(|_| allowed(DYNAMITE)) else {
            put_out(host, player, event.slot, event.stack);
            return;
        };
        let Some(level) = player.entity().level(host) else {
            return;
        };
        let mut rng = rng(host, level);
        let mark = mark_of(event.stack);
        let burnt = {
            let mut lit = lit();
            let Some(fuse) = lit
                .iter_mut()
                .find(|fuse| fuse.player == uuid && Some(fuse.mark) == mark && fuse.away > 0)
            else {
                return;
            };
            fuse.away = 0;
            let burnt = burn_in_hand(left, &mut rng);
            if let HeldFuse::Burns(left) = burnt {
                fuse.left = left;
            }
            burnt
        };
        smoke(host, level, player.entity());
        if let HeldFuse::GoesOut(sound) = burnt {
            put_out(host, player, event.slot, event.stack);
            play(host, player, sound);
        }
    }

    fn should_cause_reequip_animation(
        &self,
        _: &dyn ClientHost,
        event: &mut ShouldCauseReequipAnimationEvent<'_>,
    ) {
        let same = event.old.as_ref().is_some_and(|old| {
            old.item() == event.stack.item() && old.count() == event.stack.count()
        });
        if same && !event.slot_changed {
            event.reequip = false;
        }
    }
}

pub fn register(r: &mut dyn Registrar) {
    let item = r.item_key(DYNAMITE);
    r.item_part(item, Stick);
}

pub fn server_tick() {
    lit().retain_mut(|fuse| {
        fuse.away += 1;
        fuse.away <= MOST_TICKS_AWAY
    });
}

pub fn server_stopped() {
    lit().clear();
}
