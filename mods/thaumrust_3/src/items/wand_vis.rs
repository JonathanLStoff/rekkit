pub const VIS: &str = "vis";

pub const TOO_LITTLE: &str = "The wand does not have enough charge to do that.";

pub const SOUND: &str = "thaumrust_3:wand";
pub const SOUND_VOLUME: f32 = 0.5;

pub const MOST_DISCOUNT: i32 = 50;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CastingWand {
    Apprentice,
    Adept,
    Thaumaturge,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Charge {
    Nothing,

    Fill(i32),

    Draw(i32),
}

impl CastingWand {
    pub const ALL: [Self; 3] = [Self::Apprentice, Self::Adept, Self::Thaumaturge];

    pub fn id(self) -> &'static str {
        match self {
            Self::Apprentice => "thaumrust_3:wand_of_the_apprentice",
            Self::Adept => "thaumrust_3:wand_of_the_adept",
            Self::Thaumaturge => "thaumrust_3:wand_of_the_thaumaturge",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|wand| wand.id() == id)
    }

    pub fn max_vis(self) -> i32 {
        match self {
            Self::Apprentice => 50,
            Self::Adept => 250,
            Self::Thaumaturge => 1000,
        }
    }

    pub fn recharge_interval(self) -> i32 {
        match self {
            Self::Apprentice => 10,
            Self::Adept => 7,
            Self::Thaumaturge => 5,
        }
    }

    pub fn charge(self, vis: Option<i32>, age: i32) -> Charge {
        match vis {
            None => Charge::Fill(self.max_vis()),
            Some(vis) if vis < self.max_vis() && age % self.recharge_interval() == 0 => {
                Charge::Draw(vis + 1)
            }
            Some(_) => Charge::Nothing,
        }
    }
}

pub fn tooltip(vis: Option<i32>) -> Option<String> {
    vis.map(|vis| format!("This wand currently holds {vis} vis"))
}

pub fn discount_of(item: &str) -> i32 {
    match item {
        "thaumrust_3:goggles_of_revealing" => 5,
        "thaumrust_3:thaumaturges_robe" | "thaumrust_3:thaumaturges_leggings" => 2,
        "thaumrust_3:thaumaturges_boots" => 1,
        _ => 0,
    }
}

pub fn cost(amount: i32, discount: i32) -> i32 {
    let share = (100 - discount.min(MOST_DISCOUNT)) as f32 / 100.0;

    (amount as f32 * share + 0.5).floor() as i32
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Payment {
    Paid(i32),

    Refused { tell: bool },
}

pub fn pay(vis: Option<i32>, cost: i32, creative: bool) -> Payment {
    match vis {
        Some(vis) if vis >= cost => Payment::Paid(if creative { vis } else { vis - cost }),
        Some(_) => Payment::Refused { tell: cost > 0 },
        None => Payment::Refused { tell: false },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_casting_wands_are_known_by_their_ids() {
        for wand in CastingWand::ALL {
            assert_eq!(CastingWand::from_id(wand.id()), Some(wand));
        }
        assert_eq!(CastingWand::from_id("thaumrust_3:wand_of_fire"), None);
    }

    #[test]
    fn a_wand_without_vis_becomes_full_on_any_tick() {
        for (wand, full) in CastingWand::ALL.into_iter().zip([50, 250, 1000]) {
            assert_eq!(wand.charge(None, 3), Charge::Fill(full));
        }
    }

    #[test]
    fn each_wand_draws_at_its_interval_until_it_is_full() {
        for (wand, interval) in CastingWand::ALL.into_iter().zip([10, 7, 5]) {
            let max = wand.max_vis();
            let draws = (1..=interval * 6)
                .filter(|&age| wand.charge(Some(0), age) == Charge::Draw(1))
                .count();
            assert_eq!(draws, 6, "{wand:?}");
            assert_eq!(wand.charge(Some(0), interval + 1), Charge::Nothing);
            assert_eq!(wand.charge(Some(max - 1), interval), Charge::Draw(max));
            assert_eq!(wand.charge(Some(max), interval), Charge::Nothing);
        }
    }

    #[test]
    fn the_tooltip_says_how_much_vis_there_is() {
        let line = tooltip(Some(37));
        assert_eq!(line.as_deref(), Some("This wand currently holds 37 vis"));
        assert_eq!(
            tooltip(Some(0)).as_deref(),
            Some("This wand currently holds 0 vis")
        );
        assert_eq!(tooltip(None), None);
    }

    #[test]
    fn the_four_pieces_take_off_ten_percent_and_other_gear_nothing() {
        let set = [
            "thaumrust_3:goggles_of_revealing",
            "thaumrust_3:thaumaturges_robe",
            "thaumrust_3:thaumaturges_leggings",
            "thaumrust_3:thaumaturges_boots",
        ];
        assert_eq!(set.map(discount_of), [5, 2, 2, 1]);
        assert_eq!(discount_of("thaumrust_3:boots_of_the_traveller"), 0);
    }

    #[test]
    fn costs_round_a_half_up() {
        assert_eq!(cost(25, 0), 25);
        assert_eq!(cost(25, 5), 24);
        assert_eq!(cost(25, 10), 23);
        assert_eq!(cost(100, 10), 90);
        assert_eq!([5, 2, 1].map(|worn| cost(100, worn)), [95, 98, 99]);
        assert_eq!(cost(20, 10), 18);
        assert_eq!(cost(1, 10), 1);
        assert_eq!(cost(0, 10), 0);
    }

    #[test]
    fn worn_discounts_stop_at_half() {
        assert_eq!(cost(100, 50), 50);
        assert_eq!(cost(100, 60), 50);
        assert_eq!(cost(25, 100), 13);
    }

    #[test]
    fn a_wand_pays_with_exactly_enough_and_not_with_one_less() {
        assert_eq!(pay(Some(25), 25, false), Payment::Paid(0));
        assert_eq!(pay(Some(50), 25, false), Payment::Paid(25));
        assert_eq!(pay(Some(24), 25, false), Payment::Refused { tell: true });
    }

    #[test]
    fn a_creative_player_needs_the_vis_and_keeps_it() {
        assert_eq!(pay(Some(25), 25, true), Payment::Paid(25));
        assert_eq!(pay(Some(24), 25, true), Payment::Refused { tell: true });
    }

    #[test]
    fn a_wand_without_vis_data_refuses_in_silence() {
        assert_eq!(pay(None, 25, false), Payment::Refused { tell: false });
        assert_eq!(pay(None, 0, false), Payment::Refused { tell: false });
        assert_eq!(pay(Some(0), 0, false), Payment::Paid(0));
    }
}
