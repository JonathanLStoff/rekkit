//! A text as the grave saves it: JSON, as the game writes one in a command.

use mod_api::Text;
use mod_api::text::TextContent;
use serde_json::{Map, Value, json};

/// The longest text that is saved, in bytes. The game refuses a longer death message as well.
const LONGEST: usize = 32 << 10;
/// How many texts may stand in one another.
const DEEPEST: usize = 32;

/// What a click or the pointer on it would do is left out: the grave only says it.
pub fn to_json(text: &Text) -> String {
    let whole = value(text, DEEPEST).to_string();
    if whole.len() <= LONGEST {
        return whole;
    }
    let plain: String = text.plain().chars().take(LONGEST / 8).collect();
    json!({ "text": plain }).to_string()
}

fn value(text: &Text, depth: usize) -> Value {
    let mut value = Map::new();
    if depth == 0 {
        value.insert("text".into(), text.plain().into());
        return value.into();
    }
    let all = |texts: &[Text]| -> Value {
        let texts = texts.iter().map(|text| self::value(text, depth - 1));
        texts.collect::<Vec<_>>().into()
    };
    match &text.content {
        TextContent::Literal(line) => {
            value.insert("text".into(), line.as_str().into());
        }
        TextContent::Translatable {
            key,
            fallback,
            arguments,
        } => {
            value.insert("translate".into(), key.as_str().into());
            if let Some(fallback) = fallback {
                value.insert("fallback".into(), fallback.as_str().into());
            }
            if !arguments.is_empty() {
                value.insert("with".into(), all(arguments));
            }
        }
        // A name, a score or a key: what it says by now.
        content => {
            let mut alone = Text::literal("");
            alone.content = content.clone();
            value.insert("text".into(), alone.plain().into());
        }
    }
    let style = &text.style;
    if let Some(color) = &style.color {
        value.insert("color".into(), color.as_str().into());
    }
    let marks = [
        ("bold", style.bold),
        ("italic", style.italic),
        ("underlined", style.underlined),
        ("strikethrough", style.strikethrough),
        ("obfuscated", style.obfuscated),
    ];
    for (name, mark) in marks {
        if let Some(mark) = mark {
            value.insert(name.into(), mark.into());
        }
    }
    if !text.children.is_empty() {
        value.insert("extra".into(), all(&text.children));
    }
    value.into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_death_message_keeps_its_words_and_looks() {
        let mut name = Text::literal("Steve \"the\" miner");
        name.style.color = Some("red".into());
        let mut text = Text::translate("death.attack.player", vec![name, Text::literal("Zoe")]);
        text.style.bold = Some(true);
        let text = text.append(Text::literal("!"));
        let expected = json!({
            "translate": "death.attack.player",
            "with": [{"text": "Steve \"the\" miner", "color": "red"}, {"text": "Zoe"}],
            "bold": true,
            "extra": [{"text": "!"}],
        });
        let read: Value = serde_json::from_str(&to_json(&text)).unwrap();
        assert_eq!(read, expected);
    }

    #[test]
    fn a_text_too_long_or_too_deep_is_cut() {
        let long = to_json(&Text::literal("\u{1}".repeat(LONGEST)));
        assert!(long.len() <= LONGEST);
        let mut deep = Text::literal("x");
        for _ in 0..100 {
            deep = Text::literal("").append(deep);
        }
        assert!(to_json(&deep).matches("extra").count() <= DEEPEST);
    }
}
