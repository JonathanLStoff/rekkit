use mod_api::*;

const SIZE: &str = "Size";
const DATA: &str = "data";

#[derive(Default, Clone)]
struct Tuned {
    done: bool,
}

static TUNED: AttachmentType<Tuned> = AttachmentType {
    namespace: "twilight_forust",
    name: "maze_slime_tuned",
    default: Tuned::default,
    codec: Some(AttachmentCodec {
        encode: |state| {
            let mut nbt = Compound::default();
            let text = if state.done { "1" } else { "0" };
            nbt.insert(DATA.into(), Tag::String(text.into()));
            Ok(nbt)
        },
        decode: |nbt| {
            let done = match nbt.get(&DATA.into()) {
                Some(Tag::String(text)) => text.to_string_lossy() == "1",
                _ => false,
            };
            Ok(Tuned { done })
        },
    }),
    copy_on_death: false,
    sync: false,
};

fn size(host: &mut dyn ServerHost, id: u32) -> i32 {
    let Some(entity) = host.entity(id) else {
        return 1;
    };
    let Some(nbt) = entity.nbt(host) else {
        return 1;
    };
    match nbt.get(&SIZE.into()) {
        Some(Tag::Int(value)) => *value + 1,
        _ => 1,
    }
}

fn health(size: i32) -> f32 {
    (2 * size * size) as f32
}

pub(super) fn first_tick(host: &mut dyn ServerHost, id: u32) {
    let state = TUNED
        .get_existing(host, Holder::Entity(id))
        .ok()
        .flatten()
        .unwrap_or_default();
    if state.done {
        return;
    }
    if let Err(error) = TUNED.set(host, Holder::Entity(id), Tuned { done: true }) {
        log::error!("twilight_forust: a maze slime health flag was not saved: {error:?}");
    }
    let hp = health(size(host, id));
    let Some(entity) = host.entity(id) else {
        return;
    };
    let Some(living) = host.living(entity) else {
        return;
    };
    living.set_attribute_base(host, "minecraft:max_health", f64::from(hp));
    living.set_health(host, hp);
}
