pub const NO_MAP: i32 = -1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Held {
    Nothing,
    HeightMap(Option<u32>),
    EmptyMap,
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slot {
    Shows(i32),
    Upgrade,
    TooMany,
}

pub fn slot(held: Held, count: u32) -> Slot {
    match held {
        Held::HeightMap(_) | Held::EmptyMap if count > 1 => Slot::TooMany,
        Held::HeightMap(id) => Slot::Shows(shown(id)),
        Held::EmptyMap => Slot::Upgrade,
        Held::Nothing | Held::Other => Slot::Shows(NO_MAP),
    }
}

pub fn shown(id: Option<u32>) -> i32 {
    id.map_or(NO_MAP, |id| i32::try_from(id).unwrap_or(i32::MAX))
}

pub fn map_id(saved: i32) -> i32 {
    saved.max(NO_MAP)
}

pub fn is_active(map_id: i32) -> bool {
    map_id >= 0
}

pub fn turned(rotation: i32, by: i32) -> u8 {
    (rotation.wrapping_add(by) & 3) as u8
}

pub fn light(is_active: bool, lights_up: bool, level: i32) -> u8 {
    if is_active && lights_up {
        level.clamp(0, 15) as u8
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_height_map_is_shown() {
        assert_eq!(slot(Held::HeightMap(Some(0)), 1), Slot::Shows(0));
        assert_eq!(slot(Held::HeightMap(Some(7)), 1), Slot::Shows(7));
        assert_eq!(
            slot(Held::HeightMap(Some(u32::MAX)), 1),
            Slot::Shows(i32::MAX)
        );
        assert_eq!(slot(Held::HeightMap(None), 1), Slot::Shows(NO_MAP));
    }

    #[test]
    fn an_empty_map_is_upgraded_and_the_rest_shows_nothing() {
        assert_eq!(slot(Held::EmptyMap, 1), Slot::Upgrade);
        assert_eq!(slot(Held::EmptyMap, 2), Slot::TooMany);
        assert_eq!(slot(Held::HeightMap(Some(1)), 64), Slot::TooMany);
        assert_eq!(slot(Held::Other, 5), Slot::Shows(NO_MAP));
        assert_eq!(slot(Held::Nothing, 0), Slot::Shows(NO_MAP));
    }

    #[test]
    fn it_turns_in_quarters() {
        assert_eq!(
            [(0, -1), (0, 1), (3, 1)].map(|(at, by)| turned(at, by)),
            [3, 1, 0]
        );
        assert_eq!(turned(i32::MAX, 1), 0);
    }

    #[test]
    fn it_shines_while_it_shows_a_map() {
        assert_eq!(light(true, true, 10), 10);
        assert_eq!(light(true, true, 99), 15);
        assert_eq!(light(true, false, 10), 0);
        assert_eq!(light(false, true, 10), 0);
        assert!(is_active(0) && !is_active(map_id(-9)));
    }
}
