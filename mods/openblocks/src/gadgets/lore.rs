//! Silly names and histories for items (`LoreGenerator`), made from two grammars. The pranks of the
//! flim flam enchantment use them: one renames an item (64 letters at most), one writes the history
//! under it in lines of about 30 letters.

/// A rule of a grammar (`openmods.words`).
enum Words {
    Say(&'static str),
    /// One of these words, with `|` between them.
    Word(&'static str),
    /// One of these rules, each as likely.
    One(&'static [Words]),
    /// All of them with spaces between; what says nothing leaves no space.
    All(&'static [Words]),
    /// All of them with nothing between.
    Glued(&'static [Words]),
    /// So likely to be there.
    Maybe(f64, &'static Words),
    /// The first letter of each word large.
    Large(&'static Words),
    /// The same, and all others small.
    Title(&'static Words),
    /// A number from 1 to 10.
    Level,
    /// The item's name, or this without one.
    Item(&'static str),
    /// The player's name, or this without one.
    Player(&'static str),
}

use Words::*;

/// Whom and what a history is about.
#[derive(Clone, Copy, Default)]
struct About<'a> {
    player: Option<&'a str>,
    item: Option<&'a str>,
}

/// A hero's name. `random` gives numbers from 0 up to, but not, 1.
pub fn name(random: &mut dyn FnMut() -> f64) -> String {
    finish(&HERO.say(random, About::default()))
}

/// What is told of `player`'s `item`.
pub fn history(random: &mut dyn FnMut() -> f64, player: &str, item: &str) -> String {
    let about = About {
        player: Some(player),
        item: Some(item),
    };
    finish(&HISTORY.say(random, about))
}

/// A large first letter, and never two spaces.
fn finish(text: &str) -> String {
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    large(&text)
}

fn large(word: &str) -> String {
    let mut letters = word.chars();
    let first = letters.next().into_iter().flat_map(char::to_uppercase);
    first.chain(letters.as_str().chars()).collect()
}

/// Every word with a large first letter.
fn titled(text: &str) -> String {
    text.split_inclusive(char::is_whitespace)
        .map(large)
        .collect()
}

fn pick(random: &mut dyn FnMut() -> f64, of: usize) -> usize {
    let at = (random() * of as f64) as usize;
    at.min(of.saturating_sub(1))
}

impl Words {
    fn say(&self, random: &mut dyn FnMut() -> f64, about: About) -> String {
        match self {
            Say(word) => (*word).to_owned(),
            Word(words) => {
                let at = pick(random, words.split('|').count());
                words.split('|').nth(at).unwrap_or_default().to_owned()
            }
            One(rules) => {
                let at = pick(random, rules.len());
                let rule = rules.get(at);
                rule.map(|rule| rule.say(random, about)).unwrap_or_default()
            }
            All(rules) => {
                let said = rules.iter().map(|rule| rule.say(random, about));
                let said = said.filter(|said| !said.is_empty());
                said.collect::<Vec<_>>().join(" ")
            }
            Glued(rules) => rules.iter().map(|rule| rule.say(random, about)).collect(),
            Maybe(likely, rule) => {
                if random() < *likely {
                    rule.say(random, about)
                } else {
                    String::new()
                }
            }
            Large(rule) => titled(&rule.say(random, about)),
            Title(rule) => titled(&rule.say(random, about).to_lowercase()),
            Level => (1 + pick(random, 10)).to_string(),
            Item(or) => about.item.unwrap_or(or).to_owned(),
            Player(or) => about.player.unwrap_or(or).to_owned(),
        }
    }
}

const HERO: Words = One(&[
    Title(&All(&[
        Glued(&[
            Word("Grunnar|Hermann|Sven|Grarg|Blarf|Hans|Nathan|Oglaf|Eric|Bob|Banan|Alaric"),
            Maybe(0.6, &Word("ish|ilde|monkeybutt|son|shvili|berg|bert|us")),
        ]),
        Say("the"),
        Maybe(
            0.2,
            &Word("slightly|sometimes|mistakenly|somehow|part-time"),
        ),
        Word(
            "insane|brave|smelly|philosophical|jumping|toothless|burning|heroic|shy|\
             narcoleptic|manly|girly|non-euclidian|euphoric|misanthropic|ambivalent|\
             fictional|fetishist",
        ),
        Word(
            "babycrusher|wrestler|nitpicker|barber|anesthesiologist|sharpshooter|plumber|\
             insurance salesman|clown|empiricist|defenestrator|visigoth|nipple twister",
        ),
        Maybe(0.2, &Glued(&[Say("(lvl. "), Level, Say(")")])),
    ])),
    All(&[
        Maybe(
            0.4,
            &Word(
                "Dr.|Rev.|Ms|Mr|Prof.|Hon.|Sgt.|Cmdr.|Sir|Lady|Comrade|His Magnificence|\
                 Her Holiness|The Right Honourable",
            ),
        ),
        Word(
            "Bill|Juliet|Nigel|Steve|Parsnip|Cucumber|Ludwig|Markus|Sven|Clark|Carl|\
             Throatwobbler|Raymond|Nancy|Brian|Brunhilda|Richard|Rupert",
        ),
        Maybe(0.1, &Word("W.|T.|F.")),
        Maybe(
            0.6,
            &Glued(&[
                Say("\""),
                Word(
                    "Duckie|Nosepicker|Snort|Bomber|Ouch|Anvil|Halfslab|Radiator|Barbie|Biggles|\
                     Income Tax|Not In Face|Tea Time|Twerk|Mutalisk|Bueno|Sixpack|Yellow Snow",
                ),
                Say("\""),
            ]),
        ),
        Maybe(0.3, &Word("von|de|van|van de|de la")),
        One(&[SURNAME, Glued(&[SURNAME, Say("-"), SURNAME])]),
        Maybe(0.2, &Word("M.Sc|Ph.D|OBE|Jr.|Sr.|III|II|Esq.")),
    ]),
]);

const SURNAME: Words = Word(
    "Smith|Weston|Banana|Drum|Forklift|Ampersand|Fruitbat|Fhtagn|Svenson|Stein|\
     Gutenabend|Mangrove|Bigglesworth|Larch|Semicolon|Wurst|Nixon|Baden|Priapus",
);

/// The item, and perhaps where it is from, what happened to it, and a last remark.
const HISTORY: Words = Glued(&[
    Maybe(0.1, &Say("replica of ")),
    Large(&All(&[
        Maybe(0.9, &LOOKS),
        One(&[Item("gizmo"), Word("gizmo|thingmajig|doodad|tat|thingie")]),
        Maybe(0.9, &All(&[Say("of"), POWER])),
    ])),
    Maybe(0.05, &Say(" (TM)")),
    Maybe(0.5, &All(&[Say(","), ORIGIN])),
    Maybe(0.5, &All(&[Say(". Recently"), One(&[OWNER, RESTORED])])),
    Maybe(
        0.2,
        &All(&[
            Say("."),
            Word(
                "$1.99 each|5 quids in plain wrapper|Accept no substitues|Made in China|\
                 Batteries not included|Patent pending",
            ),
        ]),
    ),
]);

const LOOKS: Words = All(&[
    Maybe(
        0.7,
        &Word(
            "cursed|legendary|unique|penultimate|awesome|suboptimal|mighty|ridiculously|\
             slightly",
        ),
    ),
    Word(
        "overpowered|misspelled|store-brand|unsettling|unremarkable|sleazy|boring|\
         golden|junky|ergonomic|low voltage|many-angled",
    ),
]);

/// What the item is of. An item's own name takes an ending: "of Sticking".
const POWER: Words = One(&[
    Say("beating"),
    Say("bleeding"),
    Say("winds"),
    Say("things"),
    Glued(&[Item("thing"), Say("ing")]),
    Say("cooking"),
    Say("looting"),
    Say("scrubing"),
    Say("backpain"),
    Say("hernia"),
]);

const ORIGIN: Words = One(&[
    All(&[
        Word("repurposed from|originally bundled with|forged from|not to be mistaken with"),
        Maybe(0.5, &LOOKS),
        Word(
            "codpiece|loincloth|tootbrush|dental floss|eggbeater|\
             rubber chicken with a pulley in the middle|shovel|hammoc|panties|spatula|\
             fedora",
        ),
        One(&[
            Say("that nobody cares about"),
            All(&[Say("that previously belonged to"), SOMEBODY]),
        ]),
    ]),
    All(&[
        One(&[
            Say("stolen"),
            All(&[Say("loaned to"), SOMEBODY]),
            Say("imagined"),
            All(&[Say("forgotten in"), Word("post office|loo|deep hole|hurry")]),
            Say("found behind couch"),
        ]),
        Say("by"),
        HERO,
    ]),
]);

const SOMEBODY: Words = One(&[
    HERO,
    All(&[
        Word(
            "youtube personalities|dwarves|villagers|elves|tax collectors|quality testers|\
             boring people",
        ),
        Say("of"),
        PLACE,
    ]),
]);

const PLACE: Words = Title(&One(&[
    All(&[
        Maybe(0.4, &PLACE_LOOKS),
        Word("kingdom|cave|gorge|convention|pit|bazaar|land"),
        Say("of"),
        LANDS_THING,
        Maybe(0.2, &All(&[Say("and"), LANDS_THING])),
    ]),
    All(&[
        Maybe(0.6, &PLACE_LOOKS),
        Say("Mt."),
        Word("lard|butter|rotten eggs|brimstone|newts|doom|croc|flipflop"),
    ]),
    COUNTRY,
]));

const PLACE_LOOKS: Words = Word(
    "deadly|dreadful|boring|cheap|backwater|tax-free|gluten-free|dark|evil|\
     misunderstood",
);

const LANDS_THING: Words = Word(
    "loathing|meat|potatoes|hydrocarbonates|sweden|slighlty unpleasant things|\
     herpaderp|sobbing|knitting",
);

const COUNTRY: Words = Word(
    "dalania|prussia|foobaria|hot dog stand|abyssinia|zanzibar|eastasia|freedonia|\
     latveria|woolloomooloo|breslau|uzbekistan|north korea|lower intestine|\
     hyperborea",
);

const OWNER: Words = All(&[
    Word("stolen from|found in|bought in|dug out in|smuggled from"),
    PLACE,
    Say("by"),
    Maybe(
        0.3,
        &All(&[
            Word("wimp|noob|git|fool|that scoundrel|scumbag"),
            Say("named"),
        ]),
    ),
    Player("Frank"),
]);

const RESTORED: Words = All(&[
    Say("restored by"),
    One(&[
        Title(&All(&[Say("university of"), One(&[COUNTRY, SUBJECT])])),
        All(&[
            Glued(&[
                Title(&Word("lick|pick|poke|prod|smell|ring|steal|hug|kick|fwap")),
                Say("-a-"),
                Title(&Word(
                    "fish|sauce|leopard|pick|smell|mayonaise|steal|grave|derp",
                )),
            ]),
            Say("foundation"),
        ]),
        Title(&All(&[
            Word("institute|council|committee"),
            Say("of"),
            SUBJECT,
        ])),
    ]),
]);

const SUBJECT: Words = One(&[THING, All(&[THING, Say("and"), THING])]);

const THING: Words = Word("bananas|grapes|hairpins|corks|shuffling|squash|penguins");

#[cfg(test)]
mod tests {
    use super::*;

    /// Even numbers from 0 up to 1, the same in every run.
    fn random(seed: u64) -> impl FnMut() -> f64 {
        let mut state = seed;
        move || {
            state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
            let mut z = state;
            z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
        }
    }

    fn histories() -> impl Iterator<Item = String> {
        (0..2000).map(|seed| history(&mut random(seed), "Steve", "stone Axe"))
    }

    #[test]
    fn the_first_of_everything() {
        let mut first = || 0.0;
        assert_eq!(
            name(&mut first),
            "Grunnarish The Slightly Insane Babycrusher (lvl. 1)"
        );
        let told = history(&mut first, "Steve", "axe");
        let begin = "Replica of Cursed Overpowered Axe Of Beating (TM), repurposed from cursed \
                     overpowered codpiece that nobody cares about. Recently stolen from Deadly \
                     Kingdom Of Loathing And Loathing by wimp named Steve. $1.99 each";
        assert_eq!(told, begin);
    }

    #[test]
    fn the_last_of_everything_leaves_all_extras_out() {
        let mut last = || 1.0 - f64::EPSILON;
        assert_eq!(name(&mut last), "Rupert Priapus-Priapus");
        assert_eq!(history(&mut last, "Steve", "axe"), "Thingie");
    }

    #[test]
    fn every_text_begins_large_and_has_single_spaces() {
        let names = (0..2000).map(|seed| name(&mut random(seed)));
        for text in names.chain(histories()) {
            let first = text.chars().next().unwrap();
            assert!(!first.is_lowercase(), "{text}");
            assert!(!text.contains("  ") && text == text.trim(), "{text}");
            assert!(!text.contains(" ,") && !text.contains(" ."), "{text}");
        }
    }

    #[test]
    fn a_history_names_the_player_and_the_item() {
        let all: Vec<_> = histories().collect();
        let with = |part: &str| all.iter().filter(|text| text.contains(part)).count();
        // Half of the histories have an item's own name, a tenth as an ending.
        assert!((850..1200).contains(&with("Stone Axe")));
        assert!(with("Of Stone Axeing") > 100);
        // Half tell something recent, and half of those of the player.
        assert!((400..600).contains(&with("Steve")));
        assert_eq!(with("Frank"), 0);
    }

    #[test]
    fn without_names_the_grammar_has_its_own() {
        let nobody = |seed| HISTORY.say(&mut random(seed), About::default());
        assert!((0..100).any(|seed| nobody(seed).contains("Frank")));
    }

    #[test]
    fn a_name_is_never_empty_and_both_kinds_come() {
        let names: Vec<_> = (0..500).map(|seed| name(&mut random(seed))).collect();
        assert!(names.iter().all(|name| name.contains(' ')));
        let classic = names.iter().filter(|name| name.contains(" The ")).count();
        assert!((180..320).contains(&classic), "{classic}");
    }
}
