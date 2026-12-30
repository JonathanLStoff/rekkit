//! The colours of the lines added to item tooltips, their alpha in the highest byte. The engine makes room for a line
//! without alpha but draws it transparent, so every colour of a line comes from here.

/// An ordinary line.
pub const GREY: u32 = 0xFFAA_AAAA;
/// The dark purple of an arcane key's link.
pub const PURPLE: u32 = 0xFFAA_00AA;
/// A golem's accessories.
pub const DARK_GREEN: u32 = 0xFF00_AA00;

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::{Path, PathBuf};

    /// `colour` is the golem placer's, whose own test checks what `tooltip_lines` gives.
    const NAMES: [&str; 4] = ["GREY", "PURPLE", "DARK_GREEN", "colour"];

    fn sources(dir: &Path, found: &mut Vec<PathBuf>) {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                sources(&path, found);
            } else if path.extension().is_some_and(|end| end == "rs") {
                found.push(path);
            }
        }
    }

    #[test]
    fn every_colour_is_opaque() {
        for colour in [GREY, PURPLE, DARK_GREEN] {
            assert_eq!(colour >> 24, 0xFF, "{colour:08X}");
        }
    }

    /// Reads the hooks' code: a colour written beside a line, or named by its own file, could lack alpha again.
    #[test]
    fn every_added_line_has_a_colour_of_this_module() {
        let mut files = Vec::new();
        let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        sources(&src, &mut files);
        let added = concat!("event.lines", ".push((");
        let mut lines = 0;
        for path in files {
            let text = fs::read_to_string(&path).unwrap();
            for (at, _) in text.match_indices(added) {
                let line = text[at..].split(';').next().unwrap();
                let end =
                    line.trim_end_matches(|c: char| c == ')' || c == ',' || c.is_whitespace());
                let colour = end.rsplit([',', ' ']).next().unwrap();
                assert!(NAMES.contains(&colour), "{}: {line}", path.display());
                let own = NAMES.map(|name| text.contains(&format!("const {name}: u32")));
                assert!(!own.contains(&true), "{}: its own colour", path.display());
                lines += 1;
            }
        }
        assert!(lines >= 10, "only {lines} found");
    }
}
