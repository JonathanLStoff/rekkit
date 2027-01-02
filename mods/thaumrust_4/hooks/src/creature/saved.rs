use mod_api::*;

const DATA: &str = "creature";

#[derive(Clone, Copy, Default, ::serde::Serialize, ::serde::Deserialize)]
#[serde(default)]
pub(super) struct Saved {
    pub kind: Option<u8>,
    pub anger: u32,
    pub tame: bool,
    pub size: Option<u32>,
    pub age: u32,
    pub summoned: bool,
    pub shot: u32,
    pub dressed: bool,
    pub harmless: bool,
    pub boss: super::boss::Boss,
}

static SAVED: AttachmentType<Saved> = AttachmentType {
    namespace: "thaumrust_4",
    name: "creature",
    default: Saved::default,
    codec: Some(AttachmentCodec {
        encode: |saved| {
            let mut nbt = Compound::default();
            let text = ::serde_json::to_string(saved).unwrap_or_default();
            nbt.insert(DATA.into(), Tag::String(text.as_str().into()));
            Ok(nbt)
        },
        decode: |nbt| {
            let text = match nbt.get(&DATA.into()) {
                Some(Tag::String(text)) => text.to_string_lossy().to_string(),
                _ => String::new(),
            };
            Ok(::serde_json::from_str(&text).unwrap_or_default())
        },
    }),
    copy_on_death: false,
    sync: false,
};

pub(super) fn read(host: &mut dyn ServerHost, id: u32) -> Saved {
    SAVED
        .get_existing(host, Holder::Entity(id))
        .ok()
        .flatten()
        .unwrap_or_default()
}

pub(super) fn roll(host: &mut dyn ServerHost, id: u32, bound: u32) -> Option<u32> {
    let level = host.entity(id)?.level(host)?;
    let bound = i32::try_from(bound).ok()?;
    level
        .with_random(host, |random| random.next_int_bound(bound))
        .and_then(Result::ok)
        .map(i32::unsigned_abs)
}

pub(super) fn write(host: &mut dyn ServerHost, id: u32, saved: Saved) {
    if let Err(error) = SAVED.set(host, Holder::Entity(id), saved) {
        log::error!("thaumrust_4: a creature was not saved: {error:?}");
    }
}
