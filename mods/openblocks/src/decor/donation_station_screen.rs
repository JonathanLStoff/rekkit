//! The donation station's screen (`GuiDonationStation`): its layout, and what it says of the item in
//! its slot.

pub const SIZE: [f32; 2] = [176.0, 172.0];
pub const SLOT: [f32; 2] = [30.0, 30.0];
pub const INVENTORY: [f32; 2] = [8.0, 90.0];
/// `[x, y, w, h]`.
pub const BUTTON: [f32; 4] = [31.0, 60.0, 115.0, 13.0];
/// Where the button's text stands below its top.
pub const BUTTON_TEXT: f32 = 3.0;

/// The height of a line of the font.
const LINE: f32 = 9.0;

/// A text of the screen (`GuiComponentLabel`): it wraps within its box and is drawn at its scale.
#[derive(Clone, Copy, Debug)]
pub struct Label {
    pub at: [f32; 2],
    pub size: [f32; 2],
    pub scale: f32,
}

pub const NAME: Label = Label {
    at: [55.0, 31.0],
    size: [100.0, 10.0],
    scale: 1.0,
};
pub const AUTHORS: Label = Label {
    at: [55.0, 42.0],
    size: [200.0, 18.0],
    scale: 0.5,
};

impl Label {
    /// The lines of `text` that fit, each with its place. `width` measures a text at full size.
    pub fn lines(&self, text: &str, width: impl Fn(&str) -> f32) -> Vec<(String, [f32; 2])> {
        let [x, y] = self.at;
        self.all_lines(text, width)
            .into_iter()
            .take(self.most())
            .zip(0u8..)
            .map(|(line, i)| (line, [x, y + f32::from(i) * LINE * self.scale]))
            .collect()
    }

    /// The tooltip under the mouse at `mouse`: every line, when not all of them fit.
    pub fn tooltip(
        &self,
        text: &str,
        mouse: [f32; 2],
        width: impl Fn(&str) -> f32,
    ) -> Option<Vec<String>> {
        let lines = self.all_lines(text, &width);
        if lines.len() <= self.most() {
            return None;
        }
        let widest = lines.iter().map(|line| width(line)).fold(0.0, f32::max);
        let size = [
            (widest * self.scale).min(self.size[0]).round(),
            (self.most() as f32 * LINE * self.scale).round(),
        ];
        let over = (0..2).all(|i| (self.at[i]..self.at[i] + size[i]).contains(&mouse[i]));
        over.then_some(lines)
    }

    fn all_lines(&self, text: &str, width: impl Fn(&str) -> f32) -> Vec<String> {
        wrap(text, (self.size[0] / self.scale).floor(), width)
    }

    fn most(&self) -> usize {
        (self.size[1] / self.scale / LINE).floor() as usize
    }
}

/// Breaks at spaces, or within a word that alone is too wide.
fn wrap(text: &str, most: f32, width: impl Fn(&str) -> f32) -> Vec<String> {
    let mut lines = Vec::new();
    let mut line = String::new();
    for word in text.split_inclusive(' ') {
        if !line.is_empty() && width(&format!("{line}{}", word.trim_end())) > most {
            lines.push(std::mem::take(&mut line).trim_end().to_owned());
        }
        for letter in word.chars() {
            line.push(letter);
            if letter != ' ' && line.chars().count() > 1 && width(&line) > most {
                line.pop();
                lines.push(std::mem::replace(&mut line, letter.to_string()));
            }
        }
    }
    let rest = line.trim_end();
    if !rest.is_empty() {
        lines.push(rest.to_owned());
    }
    lines
}

/// The two texts for an item of the mod with this name and these authors, or of no known one.
pub fn says(of: Option<(&str, &[String])>) -> (String, String) {
    match of {
        Some((name, authors)) if !name.is_empty() => (name.to_owned(), authors.join(",")),
        Some((_, authors)) => (UNKNOWN.to_owned(), authors.join(",")),
        None => (UNKNOWN.to_owned(), String::new()),
    }
}

const UNKNOWN: &str = "Vanilla / Unknown";

#[cfg(test)]
mod tests {
    use super::*;

    /// Six to a letter.
    fn width(text: &str) -> f32 {
        text.chars().count() as f32 * 6.0
    }

    #[test]
    fn a_long_name_shows_its_first_line() {
        let lines = NAME.lines("Tinkers Construct Extras", width);
        assert_eq!(lines, [("Tinkers".to_owned(), [55.0, 31.0])]);
        assert_eq!(NAME.lines("OpenBlocks", width).len(), 1);
        assert!(NAME.lines("", width).is_empty());
    }

    #[test]
    fn authors_are_small_and_have_four_lines() {
        let many = vec!["Somebody".to_owned(); 60];
        let (_, authors) = says(Some(("Mod", &many)));
        let lines = AUTHORS.lines(&authors, width);
        assert_eq!(lines.len(), 4);
        assert!(lines.iter().all(|(line, _)| width(line) <= 400.0));
        assert_eq!(lines[1].1, [55.0, 46.5]);
    }

    #[test]
    fn too_many_authors_are_all_in_a_tooltip() {
        let many = |count| vec!["Somebody".to_owned(); count].join(",");
        let over = [60.0, 45.0];
        let tip = AUTHORS.tooltip(&many(60), over, width).expect("a tooltip");
        assert!(tip.len() > 4);
        assert_eq!(tip.concat(), many(60));
        assert_eq!(AUTHORS.tooltip(&many(60), [60.0, 41.0], width), None);
        assert_eq!(AUTHORS.tooltip(&many(60), [60.0, 60.0], width), None);
        assert_eq!(AUTHORS.tooltip(&many(9), over, width), None);
    }

    #[test]
    fn an_item_of_no_mod_is_vanilla_or_unknown() {
        assert_eq!(says(None), (UNKNOWN.to_owned(), String::new()));
        let authors = ["boq", "Lyqyd"].map(str::to_owned);
        let (name, line) = says(Some(("OpenBlocks", &authors)));
        assert_eq!((name.as_str(), line.as_str()), ("OpenBlocks", "boq,Lyqyd"));
    }
}
