//! What a guide's item says about the guide it was (`ItemGuide`).

use super::block_entity::Shape;

/// A line of the tooltip: the key of its text and what is put into it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Line {
    Numbers(&'static str, Vec<i32>),
    /// The colour as six hexadecimal digits, red first.
    Colour(&'static str, String),
    /// The shape, by the key of its name.
    Shape(&'static str, String),
}

/// By what the item saved. An item nobody placed yet has nothing and says nothing.
pub fn lines(number: impl Fn(&str) -> Option<i32>) -> Vec<Line> {
    let has = |name: &str| number(name).is_some();
    let value = |name: &str| number(name).unwrap_or(0);
    let plain = |name: &str, key| number(name).map(|v| Line::Numbers(key, vec![v]));
    let mut lines = Vec::new();
    let sized = |x: &str, y: &str, z: &str| (has(x) && has(y)) || has(z);
    if sized("NegX", "NegY", "NegZ") || sized("PosX", "PosY", "PosZ") {
        let low = ["NegX", "NegY", "NegZ"].map(|name| -value(name));
        let high = ["PosX", "PosY", "PosZ"].map(value);
        let corners = [low, high].concat();
        lines.push(Line::Numbers("openblocks.misc.box", corners));
    } else {
        // From before a guide had a size for each side.
        lines.extend(plain("Width", "openblocks.misc.width"));
        lines.extend(plain("Height", "openblocks.misc.height"));
    }
    lines.extend(plain("Depth", "openblocks.misc.depth"));
    if let Some(colour) = number("Color") {
        // `%06X` in the original's text, which the engine cannot fill.
        let digits = format!("{colour:06X}");
        lines.push(Line::Colour("openblocks.misc.color", digits));
    }
    if let Some(shape) = number("Mode").and_then(Shape::numbered) {
        lines.push(Line::Shape("openblocks.misc.shape", shape.key()));
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::super::block_entity::Guide;
    use super::*;

    #[test]
    fn a_new_item_says_nothing() {
        assert!(lines(|_| None).is_empty());
    }

    #[test]
    fn a_dropped_one_tells_its_box_colour_and_shape() {
        let saved = Guide::default().written();
        let number = |name: &str| saved.iter().find(|(n, _)| *n == name).map(|(_, v)| *v);
        assert_eq!(
            lines(number),
            [
                Line::Numbers("openblocks.misc.box", vec![-8, -8, -8, 8, 8, 8]),
                Line::Colour("openblocks.misc.color", "FFFFFF".into()),
                Line::Shape(
                    "openblocks.misc.shape",
                    "openblocks.misc.shape.sphere".into()
                ),
            ]
        );
    }

    #[test]
    fn a_colour_has_six_digits() {
        let told = |colour: i32| lines(|name| (name == "Color").then_some(colour));
        let line = |digits: &str| [Line::Colour("openblocks.misc.color", digits.into())];
        assert_eq!(told(0x00FF_FFFF), line("FFFFFF"));
        assert_eq!(told(0x0000_00FF), line("0000FF"));
    }

    #[test]
    fn a_shape_nobody_knows_is_left_out() {
        assert!(lines(|name| (name == "Mode").then_some(99)).is_empty());
    }
}
