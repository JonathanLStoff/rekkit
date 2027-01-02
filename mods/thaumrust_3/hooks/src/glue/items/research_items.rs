use crate::glue::blocks::thaumonomicon_map;
use crate::glue::tooltip::GREY;
use crate::glue::{config, net, research};
use ::serde_json::{Value, json};
use mod_api::text::TextStyle;
use mod_api::*;
use tc::items::research_items::{
    CHEAT_SHEET, CHEAT_SHEET_LINE, DISCOVERY, LEARN_SOUND, NOT_UNDERSTOOD, NOTES, PAGE_SOUND,
    THAUMONOMICON, TOOLS, Use, overlay_colour, right_click, teaches_all, tooltip, use_ink,
};
use tc::research::list::ResearchList;
use tc::research::notes::Note;

const DATA: &str = "minecraft:custom_data";
const MODEL_DATA: &str = "minecraft:custom_model_data";
const LIST: &str = "tcr";

const FROM_BLANK: &str = "from_blank";
const PAPER: &str = "minecraft:paper";

const EPIC: &str = "light_purple";

const PACK: std::ops::Range<u32> = 0..36;

pub fn register(r: &mut dyn Registrar) {
    for (id, discovery) in [(NOTES, false), (DISCOVERY, true)] {
        let item = r.item_key(id);
        r.item_part(item, Notes { discovery });
    }
    let book = r.item_key(THAUMONOMICON);
    r.item_part(book, Thaumonomicon);
}

fn data(stack: &ItemStack) -> Compound {
    let data = stack
        .components()
        .and_then(|patch| patch.as_nbt().get(&DATA.into()).cloned());
    match data {
        Some(Tag::Compound(data)) => data,
        _ => Compound::default(),
    }
}

fn number(tag: &Tag) -> Option<i32> {
    match tag {
        Tag::Byte(n) => Some(i32::from(*n)),
        Tag::Short(n) => Some(i32::from(*n)),
        Tag::Int(n) => Some(*n),
        _ => None,
    }
}

fn numbers(tag: Option<&Tag>) -> Vec<i32> {
    match tag {
        Some(Tag::ByteArray(bytes)) => bytes.iter().map(|&b| i32::from(b)).collect(),
        Some(Tag::IntArray(ints)) => ints.clone(),
        Some(Tag::List(tags)) => tags.iter().filter_map(number).collect(),
        _ => Vec::new(),
    }
}

fn from_data(data: &Compound) -> Option<Note> {
    let Some(Tag::List(notes)) = data.get(&LIST.into()) else {
        return None;
    };
    let Some(Tag::Compound(saved)) = notes.first() else {
        return None;
    };
    let Some(Tag::String(project)) = saved.get(&"project".into()) else {
        return None;
    };
    let field = |name: &str| numbers(saved.get(&name.into()));
    let note = json!({
        "project": project.to_string().ok()?,
        "tags": field("tags"),
        "progress": field("progress"),
        "failed": field("failed"),
    });
    ::serde_json::from_value(note).ok()
}

fn bytes(value: &Value) -> Vec<u8> {
    let all = value.as_array().into_iter().flatten();
    all.filter_map(|n| u8::try_from(n.as_u64()?).ok()).collect()
}

fn to_tag(note: &Note) -> Option<Tag> {
    let saved = ::serde_json::to_value(note).ok()?;
    let progress = note.counts().iter().map(|&(_, count)| count).collect();
    let fields: Compound = [
        ("project".into(), Tag::String(note.key().into())),
        ("tags".into(), Tag::ByteArray(bytes(&saved["tags"]))),
        ("progress".into(), Tag::IntArray(progress)),
        ("failed".into(), Tag::ByteArray(bytes(&saved["failed"]))),
    ]
    .into();
    Some(Tag::List(vec![Tag::Compound(fields)]))
}

pub fn read(list: &ResearchList, stack: &ItemStack) -> Option<Note> {
    let mut note = from_data(&data(stack))?;
    note.repair(list);
    Some(note)
}

fn components(list: &ResearchList, note: &Note, old: Option<Compound>) -> Option<Compound> {
    let from_blank = old
        .as_ref()
        .is_some_and(|old| old.contains_key(&FROM_BLANK.into()) || from_data(old).is_none());
    let mut data = old.unwrap_or_default();
    if from_blank {
        data.insert(FROM_BLANK.into(), Tag::Byte(1));
    }
    data.insert(LIST.into(), to_tag(note)?);
    let mut patch: Compound = [(DATA.into(), Tag::Compound(data))].into();
    if let Some(colour) = overlay_colour(list, note, note.is_finished(list), from_blank) {
        let colours = Tag::List(vec![Tag::Int(i32::try_from(colour).ok()?)]);
        let model: Compound = [("colors".into(), colours)].into();
        patch.insert(MODEL_DATA.into(), Tag::Compound(model));
    }
    Some(patch)
}

pub fn written(
    host: &dyn Host,
    list: &ResearchList,
    note: &Note,
    old: Option<&ItemStack>,
) -> Option<ItemStack> {
    let id = if note.is_finished(list) {
        DISCOVERY
    } else {
        NOTES
    };
    let mut stack = ItemStack::new(host.item_key(&Identifier::parse(id).ok()?)?, 1)?;
    let had = old.and_then(ItemStack::components);
    let patch = components(list, note, old.map(data))?;
    for patch in had.map(|had| had.as_nbt()).into_iter().chain([&patch]) {
        if let Err(error) = stack.apply_components(patch) {
            log::error!("the notes of {} were not written: {error:?}", note.key());
            return None;
        }
    }
    Some(stack)
}

fn in_pack(host: &mut dyn ServerHost, player: PlayerRef, slot: u32) -> Option<ItemStack> {
    let slot = i32::try_from(slot).ok()?;
    let player = player.uuid();
    ItemPlace::PlayerSlot { player, slot }.stack(host)
}

fn set_pack(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    slot: u32,
    stack: Option<ItemStack>,
) -> bool {
    let set = player.set_inventory_slot(host, slot, stack);
    if let Err(error) = &set {
        log::error!("slot {slot} of a player was not changed: {error:?}");
    }
    set.is_ok()
}

fn room(free: Option<u32>, paper_slot: u32, paper_left: bool) -> Option<u32> {
    let emptied = (!paper_left).then_some(paper_slot);
    free.into_iter().chain(emptied).min()
}

pub fn find_or_write(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    key: &str,
) -> Option<(Option<u32>, Note)> {
    let list = research::list(host);
    let mut ink = None;
    let mut paper = None;
    let mut free = None;
    for slot in PACK {
        let Some(stack) = in_pack(host, player, slot) else {
            free = free.or(Some(slot));
            continue;
        };
        match stack.item().id(host).as_str() {
            NOTES | DISCOVERY => {
                if let Some(note) = read(&list, &stack).filter(|note| note.key() == key) {
                    return Some((Some(slot), note));
                }
            }
            TOOLS if ink.is_none() => {
                ink = use_ink(stack.damage()).map(|damage| (slot, stack, damage));
            }
            PAPER if paper.is_none() => paper = Some((slot, stack)),
            _ => {}
        }
    }
    let (ink_slot, mut tools, damage) = ink?;
    let (paper_slot, sheets) = paper?;
    let note = Note::new(&list, key)?;
    let item = written(host, &list, &note, None)?;
    if player.is_creative(host) != Some(true) {
        tools.set_damage(damage);
        set_pack(host, player, ink_slot, Some(tools));
    }
    let left = sheets.shrink(1);
    let slot = room(free, paper_slot, left.is_some());
    set_pack(host, player, paper_slot, left);
    match slot {
        Some(at) => set_pack(host, player, at, Some(item)).then_some((slot, note)),
        None => Some((None, note)),
    }
}

pub fn put(host: &mut dyn ServerHost, player: PlayerRef, slot: Option<u32>, note: &Note) -> bool {
    let list = research::list(host);
    let Some(slot) = slot else {
        let Some(item) = written(host, &list, note, None) else {
            return false;
        };
        let dropped = player.give_stack(host, item);
        if let Err(error) = &dropped {
            log::error!("new notes were lost: {error:?}");
        }
        return dropped.is_ok();
    };
    let old = in_pack(host, player, slot);
    let item = written(host, &list, note, old.as_ref());
    item.is_some_and(|item| set_pack(host, player, slot, Some(item)))
}

struct Notes {
    discovery: bool,
}

fn learn(host: &mut dyn ServerHost, event: &UseItemEvent<'_>, note: &Note) -> Option<()> {
    let list = research::list(host);
    let known = research::known(host, event.player);
    let player = host.player(event.player)?;
    match right_click(&list, &known, Some(note)) {
        Use::Nothing => {}
        Use::Missing => {
            if let Err(error) = player.tell(host, Text::literal(NOT_UNDERSTOOD)) {
                log::error!("a player was not told what is missing: {error:?}");
            }
        }
        Use::Learn(keys) => {
            for (at, key) in keys.into_iter().enumerate() {
                if !research::complete(host, event.player, key) && at == 0 {
                    return None;
                }
            }
            if player.is_creative(host) != Some(true) {
                super::use_items::use_one(host, player, event.hand);
            }
            let (sound, volume, pitch) = LEARN_SOUND;
            let level = player.entity().level(host)?;
            let at = player.entity().position(host)?;
            level.play_sound(host, sound, at, SoundSource::Players, volume, pitch);
        }
    }
    Some(())
}

#[mod_api::horizon_part]
impl ItemPart for Notes {
    fn use_item(
        &self,
        host: HostSide<'_>,
        event: &mut UseItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let list = match &host {
            HostSide::Server(host) => research::list(&**host),
            HostSide::Client(host) => research::list(&**host),
        };

        let note = read(&list, event.stack).filter(|note| note.is_finished(&list))?;
        if let HostSide::Server(host) = host
            && learn(host, event, &note).is_none()
        {
            log::error!("{} was not learnt", note.key());
        }
        Some(InteractionResult::Consume)
    }

    fn tooltip(&self, host: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        let list = research::list(host);
        let note = read(&list, event.stack);
        for line in tooltip(&list, note.as_ref(), self.discovery) {
            event.lines.push((Text::literal(line), GREY));
        }
    }
}

fn is_cheat_sheet(data: &Compound) -> bool {
    let mark = data.get(&CHEAT_SHEET.into()).and_then(number);
    mark.is_some_and(|mark| mark != 0)
}

fn cheat_sheet_data() -> Compound {
    let mark: Compound = [(CHEAT_SHEET.into(), Tag::Byte(1))].into();
    [(DATA.into(), Tag::Compound(mark))].into()
}

struct Thaumonomicon;

fn open_map(host: &dyn ClientHost) {
    if let Some(at) = host.local_player().and_then(|p| p.entity().position(host)) {
        let (sound, volume, pitch) = PAGE_SOUND;
        let mut sound = SoundPlay::at(sound, SoundSource::Players, at);
        sound.volume = volume;
        sound.pitch = pitch;
        host.play_local_sound(&sound, 0);
    }
    thaumonomicon_map::open();
}

fn cheat_sheet_name() -> Text {
    let mut style = TextStyle::default();
    style.color = Some(EPIC.into());
    Text::translate("item.thaumrust_3.thaumonomicon", Vec::new()).with_style(style)
}

#[mod_api::horizon_part]
impl ItemPart for Thaumonomicon {
    fn use_item(
        &self,
        host: HostSide<'_>,
        event: &mut UseItemEvent<'_>,
    ) -> Option<InteractionResult> {
        match host {
            HostSide::Server(host) => {
                let allowed = config::current(host.config_files()).allow_cheat_sheet;
                if teaches_all(is_cheat_sheet(&data(event.stack)), allowed) {
                    research::complete_all(host, event.player);
                }
            }
            HostSide::Client(host) => open_map(host),
        }
        Some(InteractionResult::Consume)
    }

    fn item_name(&self, _: &dyn Host, event: &mut ItemNameEvent<'_>) {
        if is_cheat_sheet(&data(event.stack)) {
            *event.name = Some(cheat_sheet_name());
        }
    }

    fn tooltip(&self, _: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        if is_cheat_sheet(&data(event.stack)) {
            event.lines.push((Text::literal(CHEAT_SHEET_LINE), GREY));
        }
    }
}

fn shows_cheat_sheet(tab: &str, allowed: bool) -> bool {
    allowed && ["thaumrust_3:thaumrust_3", "minecraft:search"].contains(&tab)
}

pub fn creative_tab(host: &dyn Host, event: &mut EditCreativeModeTabContentsEvent<'_>) {
    let allowed = net::config_on(host, event.side).allow_cheat_sheet;
    if !shows_cheat_sheet(&event.tab.to_string(), allowed) {
        return;
    }
    let id = Identifier::parse(THAUMONOMICON).ok();
    let Some(anchor) = id.and_then(|id| host.item_key(&id)).map(ItemStack::of) else {
        return;
    };
    let mut stack = anchor.clone();
    match stack.apply_components(&cheat_sheet_data()) {
        Ok(()) => event
            .edits
            .push(CreativeTabEdit::InsertAfter { anchor, stack }),
        Err(error) => log::error!("no cheat sheet in the creative tab: {error:?}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tc::aspects::aspect::Aspect;
    use tc::research::entry::Metal;
    use tc::research::research_list;

    fn saved(progress: [i32; 3]) -> Compound {
        let fields: Compound = [
            ("project".into(), Tag::String("ALUMENTUM".into())),
            ("tags".into(), Tag::ByteArray(vec![9, 6, 7])),
            ("progress".into(), Tag::IntArray(progress.into())),
            ("failed".into(), Tag::ByteArray(vec![0; 64])),
        ]
        .into();
        [(LIST.into(), Tag::List(vec![Tag::Compound(fields)]))].into()
    }

    #[test]
    fn a_note_reads_back_as_the_original_saves_it() {
        let data = saved([4, 4, 2]);
        let note = from_data(&data).unwrap();
        assert_eq!(note.key(), "ALUMENTUM");
        let counts = [
            (Aspect::Power, 4),
            (Aspect::Fire, 4),
            (Aspect::Destruction, 2),
        ];
        assert_eq!(note.counts(), counts);
        assert_eq!(to_tag(&note).as_ref(), data.get(&LIST.into()));
    }

    #[test]
    fn the_scenarios_notes_are_finished_at_their_full_points_only() {
        let list = research_list(&Metal::ALL);
        for (progress, finished) in [([4, 4, 2], false), ([8, 8, 3], false), ([8, 8, 4], true)] {
            let note = from_data(&saved(progress)).unwrap();
            assert_eq!(note.is_finished(&list), finished, "{progress:?}");
        }
    }

    #[test]
    fn blank_notes_and_other_data_are_no_note() {
        assert!(from_data(&Compound::default()).is_none());
        let empty = [(LIST.into(), Tag::List(Vec::new()))].into();
        assert!(from_data(&empty).is_none());
    }

    #[test]
    fn the_item_keeps_other_data_and_has_the_main_aspects_colour_from_the_start() {
        let list = research_list(&Metal::ALL);
        let power = Some(Aspect::Power.color());
        for progress in [[0, 0, 0], [4, 4, 2], [8, 8, 4]] {
            let mut old = saved(progress);
            old.insert("other".into(), Tag::Int(3));
            let note = from_data(&old).unwrap();
            let patch = components(&list, &note, Some(old)).unwrap();
            let data = custom_data(&patch);
            assert_eq!(data.get(&"other".into()), Some(&Tag::Int(3)));
            assert!(data.contains_key(&LIST.into()));
            assert_eq!(colour(&patch), power, "{progress:?}");
        }
        let new = Note::new(&list, "ALUMENTUM").unwrap();
        let patch = components(&list, &new, None).unwrap();
        assert_eq!(colour(&patch), power);
        assert!(!custom_data(&patch).contains_key(&FROM_BLANK.into()));
    }

    #[test]
    fn notes_written_on_blank_ones_stay_white_until_they_are_a_discovery() {
        let list = research_list(&Metal::ALL);
        let mut item = Compound::default();
        for (progress, expected) in [
            ([0, 0, 0], None),
            ([4, 4, 2], None),
            ([8, 8, 4], Some(Aspect::Wind.color())),
        ] {
            let note = from_data(&saved(progress)).unwrap();
            let patch = components(&list, &note, Some(item)).unwrap();
            assert_eq!(colour(&patch), expected, "{progress:?}");
            item = custom_data(&patch).clone();
        }
    }

    fn custom_data(patch: &Compound) -> &Compound {
        let Some(Tag::Compound(data)) = patch.get(&DATA.into()) else {
            panic!("no custom data");
        };
        data
    }

    fn colour(patch: &Compound) -> Option<u32> {
        let Tag::Compound(model) = patch.get(&MODEL_DATA.into())? else {
            panic!("no model data");
        };
        let colours = numbers(model.get(&"colors".into()));
        assert_eq!(colours.len(), 1);
        u32::try_from(colours[0]).ok()
    }

    #[test]
    fn new_notes_take_the_first_empty_slot_also_the_papers() {
        assert_eq!(room(Some(5), 2, true), Some(5));
        assert_eq!(room(Some(5), 2, false), Some(2));
        assert_eq!(room(Some(1), 2, false), Some(1));
        assert_eq!(room(None, 2, false), Some(2));
        assert_eq!(room(None, 2, true), None);
    }

    #[test]
    fn the_cheat_sheet_is_the_marked_book_with_an_epic_name() {
        assert!(!is_cheat_sheet(&Compound::default()));
        let patch = cheat_sheet_data();
        let Some(Tag::Compound(data)) = patch.get(&DATA.into()) else {
            panic!("no custom data");
        };
        assert!(is_cheat_sheet(data));
        let unmarked = [(CHEAT_SHEET.into(), Tag::Byte(0))].into();
        assert!(!is_cheat_sheet(&unmarked));
        assert!(format!("{:?}", cheat_sheet_name()).contains(EPIC));
    }

    #[test]
    fn the_creative_tab_shows_the_cheat_sheet_only_when_allowed() {
        let ours = "thaumrust_3:thaumrust_3";
        assert!(shows_cheat_sheet(ours, true));
        assert!(!shows_cheat_sheet(ours, false));
        assert!(!shows_cheat_sheet("minecraft:combat", true));
    }
}
