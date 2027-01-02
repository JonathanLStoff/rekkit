use super::allowed;
use crate::entities::blast;
use ferris_weaponry::flight::Blast;
use ferris_weaponry::weapons::{Row, SMASH_REST_TICKS, SMASH_WEAR, SmashRest, Weapon};
use ferris_weaponry::{MOD_ID, V3};
use mod_api::*;

const HOLD_TICKS: i32 = 72_000;
const BELOW_EYES: f64 = 0.12;

static RESTS_UNTIL: AttachmentType<i64> = AttachmentType {
    namespace: MOD_ID,
    name: "smash_rests_until",
    default: || 0,
    codec: Some(AttachmentCodec {
        encode: |until| {
            let mut saved = Compound::new();
            saved.insert("until".into(), Tag::Long(*until));
            Ok(saved)
        },
        decode: |saved| match saved.get(&"until".into()) {
            Some(Tag::Long(until)) => Ok(*until),
            _ => Err(AttachmentError::Decode),
        },
    }),
    copy_on_death: true,
    sync: true,
};

fn rest(until: i64, now: i64) -> SmashRest {
    let left = until.saturating_sub(now);
    SmashRest {
        ticks: left.clamp(0, i64::from(SMASH_REST_TICKS)) as u32,
    }
}

struct Warhammer {
    id: String,
    weapon: Weapon,
}

impl Warhammer {
    fn smash(&self, host: &mut dyn ServerHost, held: u32, used: ItemKey) -> Option<()> {
        let player = host.acting_player()?;
        let (entity, holder) = (player.entity(), Holder::Player(player.uuid()));
        let level = entity.level(host)?;
        let now = level.game_time(host)?;
        let until = RESTS_UNTIL.get_existing(host, holder).ok()?.unwrap_or(0);
        let in_water = entity.is_in_water(host)?;
        let [x, y, z]: V3 = entity.eye_position(host)?;
        let mut rest = rest(until, now);
        let power = rest.release(self.weapon, held, in_water)?;
        if let Err(error) = RESTS_UNTIL.set(host, holder, now + i64::from(rest.ticks)) {
            log::error!("no smash, the rest after it cannot be kept: {error:?}");
            return None;
        }
        let living = LivingRef::new(entity);
        let in_main = living
            .equipment(host, EquipmentSlot::MainHand)
            .is_some_and(|stack| stack.item() == used);
        let (hand, slot) = if in_main {
            (Hand::Main, EquipmentSlot::MainHand)
        } else {
            (Hand::Off, EquipmentSlot::OffHand)
        };
        living.swing(host, hand, true);
        let at = [x, y - BELOW_EYES, z];
        blast::smash(host, level, entity, Blast { at, power });
        if player.is_creative(host) == Some(false) {
            living.hurt_and_break(host, slot, SMASH_WEAR as i32);
        }
        Some(())
    }
}

#[mod_api::horizon_part]
impl ItemPart for Warhammer {
    fn use_duration(&self, _: &dyn Host, event: &mut UseDurationEvent<'_>) {
        if allowed(&self.id) {
            event.duration = HOLD_TICKS;
        }
    }

    fn use_animation_v2(&self, _: &dyn Host, event: &mut UseAnimationV2Event<'_>) {
        if allowed(&self.id) {
            *event.animation = UseAnimation::Bow;
        }
    }

    fn release_using(&self, host: HostSide, event: &mut ReleaseUsingEvent<'_>) {
        let HostSide::Server(host) = host else {
            return;
        };
        if event.entity.is_none() && allowed(&self.id) {
            let held = (HOLD_TICKS - event.time_left).max(0) as u32;
            self.smash(host, held, event.stack.item());
        }
    }
}

pub fn register(r: &mut dyn Registrar) {
    for id in super::all() {
        let Some(weapon) = Weapon::of(&id).filter(|weapon| weapon.row == Row::Warhammer) else {
            continue;
        };
        let item = r.item_key(&id);
        r.item_part(item, Warhammer { id, weapon });
    }
}

fn is_warhammer(host: &dyn Host, stack: &ItemStack) -> bool {
    Weapon::of(&stack.item().id(host).to_string())
        .is_some_and(|weapon| weapon.row == Row::Warhammer)
}

fn rests<S: AttachmentStore + ?Sized>(store: &mut S, player: PlayerRef, now: i64) -> bool {
    let until = RESTS_UNTIL.get_existing(store, Holder::Player(player.uuid()));
    until
        .ok()
        .flatten()
        .is_some_and(|until| !rest(until, now).can_raise())
}

pub fn start_using(host: HostSide, event: &LivingEntityUseItemStartEvent<'_>) -> Flow {
    if event.entity.is_some() {
        return Flow::Continue;
    }
    let resting = match host {
        HostSide::Server(host) => {
            let clock = host.acting_player().and_then(|player| {
                let now = player.entity().level(host)?.game_time(host)?;
                Some((player, now))
            });
            is_warhammer(host, event.stack)
                && clock.is_some_and(|(player, now)| rests(host, player, now))
        }
        HostSide::Client(host) => {
            let clock = host.local_player().zip(host.clock());
            is_warhammer(host, event.stack)
                && clock.is_some_and(|(player, clock)| rests(host, player, clock.game_time))
        }
    };
    if resting {
        Flow::Cancel
    } else {
        Flow::Continue
    }
}
