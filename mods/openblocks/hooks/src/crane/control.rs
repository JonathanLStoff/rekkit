use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use mod_api::*;
use ox::base::config::settings;
use ox::crane::control::*;

use super::magnet::{self, SEEN};

const CHANNEL: &str = "openblocks:crane_click";

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let item = r.item_key(ITEM);
    r.item_part(item, Control);
    r.add_payload(
        PayloadDeclaration::new(
            PayloadId(CHANNEL.into()),
            "1".into(),
            PayloadProtocol::Play,
            PayloadDirection::ToServer,
            true,
            HandlerThread::Main,
        ),
        Some(Arc::new(Click)),
        None,
    );
}

pub fn holds(host: &dyn ServerHost, player: PlayerRef) -> bool {
    let held = host
        .living(player.entity())
        .and_then(|living| living.equipment(host, EquipmentSlot::MainHand));
    held.is_some_and(|stack| stack.item().id(host) == ITEM)
}

struct Click;

impl IPayloadHandler for Click {
    fn handle(
        &self,
        _: PayloadBytes,
        context: &mut dyn IPayloadContext,
    ) -> Result<(), PayloadHandleError> {
        if let Ok(player) = context.player()
            && let Ok(host) = context.server_host()
        {
            click(host, player);
        }
        Ok(())
    }
}

fn click(host: &mut dyn ServerHost, player: PlayerRef) {
    if holds(&*host, player) {
        magnet::click(host, player);
    }
}

struct Control;

#[mod_api::horizon_part]
impl ItemPart for Control {
    fn use_duration(&self, _: &dyn Host, event: &mut UseDurationEvent<'_>) {
        event.duration = HOLD;
    }

    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        match host {
            HostSide::Server(host) => {
                let player = host.player(event.player)?;
                let sneaks = player.entity().is_shift_key_down(&*host) == Some(true);
                magnet::press(player.uuid(), sneaks);
            }
            HostSide::Client(host) => {
                let body = host.local_player()?.entity();
                let sneaks = body.is_shift_key_down(&*host) == Some(true);
                let mut known = known();
                if let Some(own) = known.iter_mut().find(|one| one.own) {
                    own.extending = if settings().crane.boring_mode {
                        sneaks
                    } else {
                        !own.extending
                    };
                    own.pressed = ANSWER;
                }
            }
        }
        None
    }

    fn on_use_tick(&self, host: HostSide, event: &mut OnUseTickEvent<'_>) {
        let HostSide::Server(host) = host else {
            return;
        };
        let player = match event.entity.and_then(|entity| host.entity(entity as u32)) {
            Some(entity) => host.living(entity).and_then(|living| living.player(&*host)),
            None => host.acting_player(),
        };
        if let Some(player) = player {
            magnet::line_moves(&*host, player);
        }
    }

    fn on_entity_swing(&self, host: HostSide<'_>, event: &mut OnEntitySwingEvent<'_>) -> Flow {
        if event.hand == Hand::Main {
            match host {
                HostSide::Server(host) => {
                    if let Some(player) = host.acting_player() {
                        click(host, player);
                    }
                }
                HostSide::Client(host) => {
                    let id = PayloadId(CHANNEL.into());
                    if let Err(error) = host.queue_payload_to_server(&id, PayloadBytes(Vec::new()))
                    {
                        log::debug!("{CHANNEL}: {error:?}");
                    }
                }
            }
        }
        Flow::Cancel
    }

    fn on_left_click_entity(
        &self,
        _: &mut dyn ServerHost,
        _: &mut OnLeftClickEntityEvent<'_>,
    ) -> Flow {
        Flow::Cancel
    }
}

const ANSWER: u8 = 40;

#[derive(Clone, Copy)]
struct Known {
    own: bool,
    owner: [f64; 3],
    extending: bool,
    pressed: u8,
    carries: bool,
    over_something: bool,
}

static KNOWN: Mutex<Vec<Known>> = Mutex::new(Vec::new());

fn known() -> MutexGuard<'static, Vec<Known>> {
    KNOWN.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn left_the_world() {
    known().clear();
}

pub fn client_tick_post(host: &dyn ClientHost) {
    let Ok(rows) = host.query(&SEEN) else {
        return;
    };
    let me = host.local_player().map(|player| player.entity().id());
    let mut known = known();
    let pressed = known
        .iter()
        .find(|one| one.own && one.pressed > 0)
        .map(|one| (one.extending, one.pressed - 1));
    let now = rows.iter().flatten().filter_map(|row| {
        let seen = row.value;
        let owner = u32::try_from(seen.owner).ok()?;
        let own = me == Some(owner);
        let pressed = pressed.filter(|&(extending, _)| own && extending != seen.extending);
        let (extending, pressed) = pressed.unwrap_or((seen.extending, 0));
        Some(Known {
            own,
            owner: host.entity(owner)?.position(host)?,
            extending,
            pressed,
            carries: seen.load.is_some(),
            over_something: seen.over_something,
        })
    });
    *known = now.collect();
}

pub fn register_item_models(event: &mut RegisterItemModelsEvent<'_>) {
    event.models.push(ITEM.into());
}

pub fn item_model_update(event: &mut ItemModelUpdateEvent<'_>) {
    const NEAR: f64 = 1.5;
    if event.kind != ITEM {
        return;
    }
    let in_hand = matches!(
        event.display,
        ItemDisplayContext::FirstPersonLeftHand
            | ItemDisplayContext::FirstPersonRightHand
            | ItemDisplayContext::ThirdPersonLeftHand
            | ItemDisplayContext::ThirdPersonRightHand
    );
    let crane = event.owner.filter(|_| in_hand).and_then(|owner| {
        let known = known();
        let is_his = |one: &&Known| {
            if owner.is_local_player {
                return one.own;
            }
            let mut apart = one.owner.iter().zip(owner.position);
            !one.own && apart.all(|(a, b)| (a - b).abs() < NEAR)
        };
        let one = known.iter().find(is_his)?;
        Some(Shown {
            in_use: owner.using_this_item,
            extending: one.extending,
            carries: one.carries,
            over_something: one.over_something,
        })
    });
    event.models.push(picture(crane).into());
}
