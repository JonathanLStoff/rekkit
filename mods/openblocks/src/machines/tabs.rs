//! What the machines' screens share: the tabs at the right edge with a side selector in each
//! (`GuiComponentTabWrapper`, `GuiComponentTab`, `GuiConfigurableSlots`), the tank's gauge and the
//! progress arrow. Places on a tab count from its top left, those of a screen from the screen's.

use super::sides::Direction;
use super::trackball::Trackball;

/// `StandardPalette`: what the sheet's grey is multiplied with.
pub const BLUE: u32 = 0x87_84C8;
pub const LIGHT_BLUE: u32 = 0x84_C7C8;
pub const GREEN: u32 = 0x84_C892;
pub const YELLOW: u32 = 0xC7_C884;

/// The set of sides a tab is for, how it looks, and its automatic flag if it has one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tab {
    pub colour: u32,
    /// The item on it, and whether it shines as an enchanted one.
    pub icon: &'static str,
    pub shines: bool,
    /// The lang key of its text.
    pub label: &'static str,
    /// The number of its flag among the machine's; the vacuum hopper's tabs have none.
    pub flag: Option<usize>,
}

impl Tab {
    pub const fn new(colour: u32, icon: &'static str, label: &'static str) -> Self {
        Self {
            colour,
            icon,
            shines: false,
            label,
            flag: None,
        }
    }

    /// With the box that switches the machine's flag `number`.
    pub const fn with_flag(self, number: usize) -> Self {
        Self {
            flag: Some(number),
            ..self
        }
    }

    pub const fn shining(self) -> Self {
        Self {
            shines: true,
            ..self
        }
    }

    /// A tab without a box has its text above the cube.
    pub fn label_at(&self) -> [f32; 2] {
        match self.flag {
            Some(_) => [22.0, 82.0],
            None => [24.0, 10.0],
        }
    }
}

pub const FOLDED: f32 = 24.0;
pub const OPEN: f32 = 100.0;
/// How far a tab reaches into the screen, and the first one's top.
const INTO: f32 = 5.0;
const TOP: f32 = 4.0;
pub const ICON: [f32; 2] = [3.0, 3.0];
/// The square the cube turns in.
pub const CUBE: [f32; 4] = [15.0, 15.0, 70.0, 70.0];
const CUBE_MIDDLE: [f32; 2] = [50.0, 50.0];
/// The ball the mouse turns lies beside the cube: `GuiComponentSideSelector#render` takes the
/// cube's whole size from the mouse in the tab, not where the cube is and half of that.
const BALL_MIDDLE: [f32; 2] = [70.0, 70.0];
pub const CHECKBOX: [f32; 4] = [10.0, 82.0, 8.0, 8.0];
/// On the sheet: the box empty and ticked.
pub const CHECKBOX_SHEET: [[f32; 2]; 2] = [[0.0, 62.0], [16.0, 62.0]];

/// What a tank's gauge is on a screen, and its border's colour.
pub const GAUGE_SIZE: [f32; 2] = [17.0, 37.0];
pub const GAUGE_BORDER: u32 = 0xC6_C6C6;

/// Where the fluid stands in the gauge at `at`; None when it is empty.
pub fn gauge_fluid([x, y]: [f32; 2], amount: u32, capacity: u32) -> Option<[f32; 4]> {
    let [w, h] = GAUGE_SIZE;
    let full = (f64::from(amount) / f64::from(capacity.max(1))).min(1.0) as f32;
    let high = (h - 3.0) * full;
    // As in the original the fluid ends 3 above the foot, but is measured from the foot.
    (high > 3.0).then_some([x + 3.0, y + h - high, w - 6.0, high - 3.0])
}

/// The progress arrow, empty and full, on the sheet, and its size.
pub const ARROW_SHEET: [[f32; 2]; 2] = [[0.0, 38.0], [0.0, 50.0]];
pub const ARROW_SIZE: [f32; 2] = [29.0, 12.0];

pub fn arrow_width(progress: i32, most: i32) -> f32 {
    let share = progress.max(0) as f32 / most.max(1) as f32;
    (share * ARROW_SIZE[0]).round().min(ARROW_SIZE[0])
}

/// What a press asks the machine for, sent as the number of a menu button.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Change {
    /// Of the tab with this number.
    Side(usize, Direction),
    Flag(usize),
}

/// The button of a press that only the screen itself is about: the machine does nothing.
pub const NOTHING: i32 = 0;
/// A screen's own buttons (a slider) are numbered from here.
pub const OWN_BUTTONS: i32 = 1000;
const FOR_EACH: i32 = 8;

impl Change {
    pub fn button(self) -> i32 {
        let (tab, what) = match self {
            Self::Side(tab, side) => (tab, side as i32),
            Self::Flag(tab) => (tab, 6),
        };
        1 + tab as i32 * FOR_EACH + what
    }

    pub fn of_button(button: i32) -> Option<Self> {
        if !(1..OWN_BUTTONS).contains(&button) {
            return None;
        }
        let tab = ((button - 1) / FOR_EACH) as usize;
        match ((button - 1) % FOR_EACH) as usize {
            6 => Some(Self::Flag(tab)),
            side => Direction::ALL.get(side).map(|&side| Self::Side(tab, side)),
        }
    }
}

/// The tabs of the screen that is open.
#[derive(Clone, Debug)]
pub struct Tabs {
    tabs: &'static [Tab],
    /// The screen's width.
    width: f32,
    active: Option<usize>,
    /// How wide and high each one is; they grow and shrink at once in both.
    sizes: Vec<f64>,
    balls: Vec<Trackball>,
    look: [f32; 2],
}

impl Tabs {
    /// For a player who looks along `look`, yaw and pitch.
    pub fn new(tabs: &'static [Tab], width: f32, look: [f32; 2]) -> Self {
        Self {
            tabs,
            width,
            active: None,
            sizes: vec![FOLDED.into(); tabs.len()],
            balls: vec![Trackball::seen_by(look[0], look[1]); tabs.len()],
            look,
        }
    }

    /// One picture later.
    pub fn grow(&mut self) {
        for (i, size) in self.sizes.iter_mut().enumerate() {
            let goal = f64::from(if self.active == Some(i) { OPEN } else { FOLDED });
            if size.round() != goal {
                *size += (goal - *size) / 4.0;
            }
        }
    }

    /// Each tab and where it is on the screen.
    pub fn places(&self) -> impl Iterator<Item = (&'static Tab, [f32; 4])> + '_ {
        let mut top = TOP;
        self.tabs.iter().zip(&self.sizes).map(move |(tab, size)| {
            let size = size.round() as f32;
            let place = [self.width - INTO, top, size, size];
            top += size - 1.0;
            (tab, place)
        })
    }

    /// The tab that has unfolded: its number, its look, its corner and its cube.
    pub fn open(&self) -> Option<(usize, &'static Tab, [f32; 2], &Trackball)> {
        let i = self.active?;
        let (tab, [x, y, size, _]) = self.places().nth(i)?;
        (size == OPEN).then(|| (i, tab, [x, y], &self.balls[i]))
    }

    fn tab_at(&self, [x, y]: [f32; 2]) -> Option<usize> {
        // Neighbours share a row; the lower one is drawn over it.
        let places: Vec<_> = self.places().collect();
        places.iter().rposition(|(_, [left, top, w, h])| {
            (*left..left + w).contains(&x) && (*top..top + h).contains(&y)
        })
    }

    /// The side of the open tab's cube under the mouse.
    pub fn side_at(&self, at: [f32; 2]) -> Option<Direction> {
        let (_, _, corner, ball) = self.open()?;
        ball.side_at(from(corner, CUBE_MIDDLE, at))
    }

    /// A press of a button: None where no tab is, else the number to send. Only the left one
    /// chooses a side, the right one turns the cube.
    pub fn press(&mut self, at: [f32; 2], left: bool) -> Option<i32> {
        let i = self.tab_at(at)?;
        if self.active != Some(i) {
            self.active = Some(i);
            return Some(NOTHING);
        }
        let (tab, [x, y, ..]) = self.places().nth(i)?;
        let own = [at[0] - x, at[1] - y];
        if own[0] < FOLDED && own[1] < FOLDED {
            self.active = None;
            return Some(NOTHING);
        }
        if self.open().is_none() {
            return Some(NOTHING);
        }
        let [x, y, w, h] = CHECKBOX;
        let ticks = (x..x + w).contains(&own[0]) && (y..y + h).contains(&own[1]);
        let change = if ticks && tab.flag.is_some() {
            Some(Change::Flag(i))
        } else {
            let side = self.side_at(at).filter(|_| left);
            side.map(|side| Change::Side(i, side))
        };
        Some(change.map_or(NOTHING, Change::button))
    }

    /// Whether a press here is on a tab.
    pub fn covers(&self, at: [f32; 2]) -> bool {
        self.tab_at(at).is_some()
    }

    /// The right button goes down: it turns the cube.
    pub fn grab(&mut self, at: [f32; 2]) {
        self.with_ball(at, Trackball::grab);
    }

    pub fn drag(&mut self, at: [f32; 2]) {
        self.with_ball(at, Trackball::drag);
    }

    /// The middle button: as the player sees the block again.
    pub fn turn_back(&mut self) {
        let [yaw, pitch] = self.look;
        self.with_ball([0.0; 2], |ball, _| *ball = Trackball::seen_by(yaw, pitch));
    }

    fn with_ball(&mut self, at: [f32; 2], act: impl FnOnce(&mut Trackball, [f64; 2])) {
        if let Some((i, _, corner, _)) = self.open() {
            let at = from(corner, BALL_MIDDLE, at);
            act(&mut self.balls[i], at);
        }
    }
}

/// `at` from a point of the tab whose corner is given.
fn from(corner: [f32; 2], point: [f32; 2], at: [f32; 2]) -> [f64; 2] {
    std::array::from_fn(|i| f64::from(at[i] - corner[i] - point[i]))
}

#[cfg(test)]
mod tests {
    use super::*;

    const TABS: [Tab; 2] = [
        Tab::new(BLUE, "minecraft:stone", "a").with_flag(2),
        Tab::new(GREEN, "minecraft:dirt", "b"),
    ];

    fn unfolded(at: [f32; 2]) -> Tabs {
        let mut tabs = Tabs::new(&TABS, 176.0, [0.0, 0.0]);
        assert_eq!(tabs.press(at, true), Some(NOTHING));
        assert!(tabs.open().is_none(), "it unfolds first");
        for _ in 0..40 {
            tabs.grow();
        }
        tabs
    }

    #[test]
    fn folded_tabs_stand_below_each_other_at_the_edge() {
        let mut tabs = Tabs::new(&TABS, 176.0, [0.0, 0.0]);
        let places: Vec<_> = tabs.places().map(|(_, place)| place).collect();
        assert_eq!(
            places,
            [[171.0, 4.0, 24.0, 24.0], [171.0, 27.0, 24.0, 24.0]]
        );
        assert_eq!(tabs.press([170.0, 10.0], true), None);
        assert_eq!(tabs.press([196.0, 10.0], true), None);
        assert!(tabs.covers([180.0, 40.0]) && !tabs.covers([180.0, 60.0]));
    }

    #[test]
    fn an_open_tab_moves_the_next_one_down_and_a_press_on_its_icon_closes_it() {
        let mut tabs = unfolded([180.0, 10.0]);
        let places: Vec<_> = tabs.places().map(|(_, place)| place).collect();
        assert_eq!(places[0], [171.0, 4.0, 100.0, 100.0]);
        assert_eq!(places[1], [171.0, 103.0, 24.0, 24.0]);
        assert_eq!(tabs.press([180.0, 110.0], true), Some(NOTHING));
        for _ in 0..40 {
            tabs.grow();
        }
        assert_eq!(tabs.open().map(|open| open.0), Some(1));
        assert_eq!(tabs.press([180.0, 30.0], true), Some(NOTHING));
        assert!(tabs.open().is_none());
    }

    #[test]
    fn a_press_on_the_cube_or_the_box_is_a_change() {
        let mut tabs = unfolded([180.0, 10.0]);
        let north = Change::Side(0, Direction::North).button();
        assert_eq!(tabs.press([221.0, 54.0], true), Some(north));
        assert_eq!(tabs.press([221.0, 54.0], false), Some(NOTHING));
        assert_eq!(tabs.press([171.0 + 14.0, 4.0 + 86.0], true), Some(7));
        assert_eq!(tabs.press([171.0 + 90.0, 4.0 + 95.0], true), Some(NOTHING));
        // The second tab has no box.
        let mut tabs = unfolded([180.0, 40.0]);
        assert_eq!(tabs.press([171.0 + 14.0, 27.0 + 86.0], true), Some(NOTHING));
        assert_eq!(
            tabs.press([221.0, 77.0], true).and_then(Change::of_button),
            { Some(Change::Side(1, Direction::North)) }
        );
    }

    #[test]
    fn the_cube_turns_with_the_mouse_and_back() {
        let mut tabs = unfolded([180.0, 10.0]);
        let middle = [221.0, 54.0];
        let ball = [241.0, 74.0];
        tabs.grab(ball);
        tabs.drag([ball[0] + 28.28, ball[1]]);
        assert_eq!(tabs.side_at(middle), Some(Direction::East));
        tabs.turn_back();
        assert_eq!(tabs.side_at(middle), Some(Direction::North));
    }

    #[test]
    fn a_button_is_its_change_and_no_other_number_is_one() {
        for tab in 0..4 {
            for side in Direction::ALL {
                let change = Change::Side(tab, side);
                assert_eq!(Change::of_button(change.button()), Some(change));
            }
            let change = Change::Flag(tab);
            assert_eq!(Change::of_button(change.button()), Some(change));
        }
        for button in [NOTHING, 8, -1, i32::MIN, i32::MAX, OWN_BUTTONS] {
            assert_eq!(Change::of_button(button), None);
        }
    }

    #[test]
    fn the_gauge_and_the_arrow_fill_with_what_they_show() {
        assert_eq!(gauge_fluid([140.0, 18.0], 0, 160), None);
        let full = gauge_fluid([140.0, 18.0], 160, 160);
        assert_eq!(full, Some([143.0, 21.0, 11.0, 31.0]));
        let half = gauge_fluid([140.0, 18.0], 80, 160);
        assert_eq!(half, Some([143.0, 38.0, 11.0, 14.0]));
        assert_eq!(gauge_fluid([140.0, 18.0], 500, 160), full);
        assert_eq!(
            [0, 20, 40, 99].map(|p| arrow_width(p, 40)),
            [0.0, 15.0, 29.0, 29.0]
        );
    }
}
