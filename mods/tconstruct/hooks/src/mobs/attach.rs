use mod_api::*;

const SIZE: &str = "Size";
const JUMP: &str = "JumpDelay";

#[derive(Default, Clone)]
struct Slime {
    size: u8,
    jump: u32,
}

static SLIME: AttachmentType<Slime> = AttachmentType {
    namespace: "tconstruct",
    name: "blue_slime_size",
    default: Slime::default,
    codec: Some(AttachmentCodec {
        encode: |state| {
            let mut nbt = Compound::default();
            nbt.insert(SIZE.into(), Tag::Int(i32::from(state.size)));
            nbt.insert(JUMP.into(), Tag::Int(state.jump as i32));
            Ok(nbt)
        },
        decode: |nbt| {
            let size = match nbt.get(&SIZE.into()) {
                Some(Tag::Int(value)) => (*value).clamp(0, 8) as u8,
                _ => 0,
            };
            let jump = match nbt.get(&JUMP.into()) {
                Some(Tag::Int(value)) => (*value).max(0) as u32,
                _ => 0,
            };
            Ok(Slime { size, jump })
        },
    }),
    copy_on_death: false,
    sync: false,
};

pub fn get(host: &mut dyn ServerHost, id: u32) -> Option<u8> {
    SLIME
        .get_existing(host, Holder::Entity(id))
        .ok()
        .flatten()
        .map(|slime| slime.size)
        .filter(|size| *size > 0)
}

fn update(host: &mut dyn ServerHost, id: u32, change: impl FnOnce(&mut Slime)) {
    let mut slime = SLIME
        .get_existing(host, Holder::Entity(id))
        .ok()
        .flatten()
        .unwrap_or_default();
    change(&mut slime);
    if let Err(error) = SLIME.set(host, Holder::Entity(id), slime) {
        log::error!("tconstruct: a blue slime state was not saved: {error:?}");
    }
}

pub fn put(host: &mut dyn ServerHost, id: u32, size: u8) {
    update(host, id, |slime| slime.size = size);
}

pub fn countdown(host: &mut dyn ServerHost, id: u32) -> u32 {
    let mut left = 0;
    update(host, id, |slime| {
        slime.jump = slime.jump.saturating_sub(1);
        left = slime.jump;
    });
    left
}

pub fn set_jump(host: &mut dyn ServerHost, id: u32, ticks: u32) {
    update(host, id, |slime| slime.jump = ticks);
}
