use std::collections::{BTreeMap, BTreeSet};

pub const MAX_FREQ: u16 = 5000;
pub const DEFAULT_PUBLIC: u16 = 1000;
pub const DEFAULT_QUOTA: u16 = 50;
pub const NAME_LIMIT: usize = 20;
pub const COLOUR_COUNT: u8 = 14;

pub const COLOURS: [(&str, u32); 14] = [
    ("red", 0xB02E26),
    ("green", 0x5E7C16),
    ("brown", 0x835432),
    ("blue", 0x3C44AA),
    ("purple", 0x8932B8),
    ("cyan", 0x169C9C),
    ("light gray", 0x9D9D97),
    ("gray", 0x474F52),
    ("pink", 0xF38BAA),
    ("lime", 0x80C71F),
    ("yellow", 0xFED83D),
    ("light blue", 0x3AB3DA),
    ("magenta", 0xC74EBD),
    ("orange", 0xF9801D),
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Book {
    pub public_limit: u16,
    pub shared_limit: u16,
    pub private_quota: u16,
    pub names: BTreeMap<u16, String>,
    pub colours: BTreeMap<u16, u8>,
    pub owners: BTreeMap<u16, String>,
    pub jammed: BTreeMap<String, BTreeSet<u16>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NameError {
    Freq,
    Invalid,
    Taken,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OwnerError {
    Freq,
    Public,
    Quota,
    Player,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Transceiver,
    BlazeTransceiver,
    Triangulator,
    Remote,
    Tracker,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Answer {
    pub lines: Vec<String>,
    pub told_player: Option<String>,
}

impl Default for Book {
    fn default() -> Self {
        Self {
            public_limit: DEFAULT_PUBLIC,
            shared_limit: MAX_FREQ,
            private_quota: DEFAULT_QUOTA,
            names: BTreeMap::new(),
            colours: BTreeMap::new(),
            owners: BTreeMap::new(),
            jammed: BTreeMap::new(),
        }
    }
}

pub fn valid(freq: u16) -> bool {
    (1..=MAX_FREQ).contains(&freq)
}

pub fn colour_rgb(colour: u8) -> Option<u32> {
    COLOURS.get(usize::from(colour)).map(|entry| entry.1)
}

pub fn colour_name(colour: u8) -> Option<&'static str> {
    COLOURS.get(usize::from(colour)).map(|entry| entry.0)
}

fn colour_title(colour: u8) -> String {
    let name = colour_name(colour).unwrap_or("");
    let mut chars = name.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

fn clean_name(raw: &str) -> Option<String> {
    let name = raw.trim();
    let ok = !name.is_empty()
        && name.chars().count() <= NAME_LIMIT
        && name.chars().all(|c| !c.is_control());
    ok.then(|| name.to_string())
}

fn clean_player(raw: &str) -> bool {
    !raw.is_empty() && !raw.chars().any(char::is_whitespace)
}

fn span(start: u16, end: u16) -> String {
    if start == end {
        start.to_string()
    } else {
        format!("{start}-{end}")
    }
}

fn runs(freqs: impl Iterator<Item = u16>) -> Vec<(u16, u16)> {
    let mut out: Vec<(u16, u16)> = Vec::new();
    for freq in freqs {
        match out.last_mut() {
            Some(last) if last.1 + 1 == freq => last.1 = freq,
            _ => out.push((freq, freq)),
        }
    }
    out
}

fn parse_freq(text: &str) -> Option<u16> {
    text.parse::<u16>().ok().filter(|n| valid(*n))
}

fn parse_range(text: &str) -> Option<(u16, u16)> {
    let (start, end) = match text.split_once('-') {
        Some((a, b)) => (a.parse::<u16>().ok()?, b.parse::<u16>().ok()?),
        None => {
            let n = text.parse::<u16>().ok()?;
            (n, n)
        }
    };
    (valid(start) && valid(end) && start <= end).then_some((start, end))
}

impl Book {
    pub fn may_use(&self, player: &str, freq: u16) -> bool {
        if freq == 0 {
            return true;
        }
        if freq > MAX_FREQ {
            return false;
        }
        if freq <= self.public_limit {
            return true;
        }
        if self.is_jammed(player, freq) {
            return false;
        }
        match self.owners.get(&freq) {
            Some(owner) => owner.eq_ignore_ascii_case(player),
            None => true,
        }
    }

    pub fn is_jammed(&self, player: &str, freq: u16) -> bool {
        self.jammed
            .get(player)
            .is_some_and(|set| set.contains(&freq))
    }

    pub fn name(&self, freq: u16) -> Option<&str> {
        self.names.get(&freq).map(String::as_str)
    }

    pub fn set_name(&mut self, freq: u16, name: &str) -> Result<(), NameError> {
        if !valid(freq) {
            return Err(NameError::Freq);
        }
        let name = clean_name(name).ok_or(NameError::Invalid)?;
        let taken = self
            .names
            .iter()
            .any(|(other, used)| *other != freq && used.eq_ignore_ascii_case(&name));
        if taken {
            return Err(NameError::Taken);
        }
        self.names.insert(freq, name);
        Ok(())
    }

    pub fn clear_name(&mut self, freq: u16) -> bool {
        self.names.remove(&freq).is_some()
    }

    pub fn colour(&self, freq: u16) -> Option<u8> {
        self.colours.get(&freq).copied()
    }

    pub fn set_colour(&mut self, freq: u16, colour: Option<u8>) -> bool {
        if !valid(freq) {
            return false;
        }
        match colour {
            Some(c) if c >= COLOUR_COUNT => false,
            Some(c) => {
                self.colours.insert(freq, c);
                true
            }
            None => {
                self.colours.remove(&freq);
                true
            }
        }
    }

    pub fn owner(&self, freq: u16) -> Option<&str> {
        self.owners.get(&freq).map(String::as_str)
    }

    pub fn owned_count(&self, player: &str) -> usize {
        self.owners
            .values()
            .filter(|owner| owner.eq_ignore_ascii_case(player))
            .count()
    }

    pub fn set_owner(&mut self, freq: u16, player: &str) -> Result<(), OwnerError> {
        if !valid(freq) {
            return Err(OwnerError::Freq);
        }
        if freq <= self.public_limit {
            return Err(OwnerError::Public);
        }
        if !clean_player(player) {
            return Err(OwnerError::Player);
        }
        if self
            .owner(freq)
            .is_some_and(|owner| owner.eq_ignore_ascii_case(player))
        {
            return Ok(());
        }
        if self.owned_count(player) >= usize::from(self.private_quota) {
            return Err(OwnerError::Quota);
        }
        self.owners.insert(freq, player.to_string());
        Ok(())
    }

    pub fn clear_owner(&mut self, freq: u16) -> bool {
        self.owners.remove(&freq).is_some()
    }

    pub fn set_public(&mut self, n: u16) -> bool {
        if !valid(n) {
            return false;
        }
        self.public_limit = n;
        self.owners.retain(|freq, _| *freq > n);
        true
    }

    pub fn set_shared(&mut self, n: u16) -> bool {
        if !valid(n) {
            return false;
        }
        let old = self.shared_limit;
        self.shared_limit = n;
        for set in self.jammed.values_mut() {
            if old < MAX_FREQ && set.contains(&(old + 1)) {
                set.retain(|freq| *freq <= old);
                set.extend((n + 1)..=MAX_FREQ);
            }
        }
        self.owners.retain(|freq, _| *freq <= n);
        true
    }

    pub fn set_quota(&mut self, n: u16) -> bool {
        if n > MAX_FREQ {
            return false;
        }
        self.private_quota = n;
        true
    }

    pub fn set_jam(&mut self, player: &str, start: u16, end: u16, jammed: bool) {
        let set = self.jammed.entry(player.to_string()).or_default();
        for freq in start..=end {
            if jammed {
                set.insert(freq);
            } else {
                set.remove(&freq);
            }
        }
        if set.is_empty() {
            self.jammed.remove(player);
        }
    }

    pub fn usable_names(&self, player: &str, prefix: &str) -> Vec<(String, u16)> {
        let prefix = prefix.to_ascii_lowercase();
        let mut out: Vec<(String, u16)> = self
            .names
            .iter()
            .filter(|(freq, name)| {
                self.may_use(player, **freq) && name.to_ascii_lowercase().starts_with(&prefix)
            })
            .map(|(freq, name)| (name.clone(), *freq))
            .collect();
        out.sort_by(|a, b| {
            a.0.to_ascii_lowercase()
                .cmp(&b.0.to_ascii_lowercase())
                .then(a.1.cmp(&b.1))
        });
        out
    }

    pub fn to_text(&self) -> String {
        let mut out = String::new();
        out.push_str(&format!("public {}\n", self.public_limit));
        out.push_str(&format!("shared {}\n", self.shared_limit));
        out.push_str(&format!("quota {}\n", self.private_quota));
        for (freq, name) in &self.names {
            out.push_str(&format!("name {freq} {name}\n"));
        }
        for (freq, colour) in &self.colours {
            out.push_str(&format!("colour {freq} {colour}\n"));
        }
        for (freq, owner) in &self.owners {
            out.push_str(&format!("owner {freq} {owner}\n"));
        }
        for (player, set) in &self.jammed {
            for (start, end) in runs(set.iter().copied()) {
                out.push_str(&format!("jam {player} {}\n", span(start, end)));
            }
        }
        out
    }

    pub fn from_text(text: &str) -> Self {
        let mut book = Self::default();
        for line in text.lines() {
            book.load_line(line.trim_end_matches('\r'));
        }
        book
    }

    fn load_line(&mut self, line: &str) -> Option<()> {
        let mut parts = line.splitn(3, ' ');
        let key = parts.next()?;
        let first = parts.next()?;
        let rest = parts.next();
        match key {
            "public" => {
                self.public_limit = parse_freq(first)?;
            }
            "shared" => {
                self.shared_limit = parse_freq(first)?;
            }
            "quota" => {
                let n = first.parse::<u16>().ok().filter(|n| *n <= MAX_FREQ)?;
                self.private_quota = n;
            }
            "name" => {
                let freq = parse_freq(first)?;
                let name = clean_name(rest?)?;
                let taken = self
                    .names
                    .iter()
                    .any(|(other, used)| *other != freq && used.eq_ignore_ascii_case(&name));
                if taken {
                    return None;
                }
                self.names.insert(freq, name);
            }
            "colour" => {
                let freq = parse_freq(first)?;
                let colour = rest?.parse::<u8>().ok().filter(|c| *c < COLOUR_COUNT)?;
                self.colours.insert(freq, colour);
            }
            "owner" => {
                let freq = parse_freq(first)?;
                let owner = rest?;
                if !clean_player(owner) {
                    return None;
                }
                self.owners.insert(freq, owner.to_string());
            }
            "jam" => {
                let (start, end) = parse_range(rest?)?;
                self.set_jam(first, start, end, true);
            }
            _ => return None,
        }
        Some(())
    }
}

pub fn item_name(kind: Kind, freq: u16, book: &Book) -> String {
    match kind {
        Kind::Transceiver => "Wireless Transceiver".to_string(),
        Kind::BlazeTransceiver => "Blaze Transceiver".to_string(),
        Kind::Tracker => {
            if !valid(freq) {
                "Wireless Tracker".to_string()
            } else if let Some(name) = book.name(freq) {
                name.to_string()
            } else {
                format!("Wireless Tracker {freq}")
            }
        }
        Kind::Triangulator | Kind::Remote => {
            let base = if kind == Kind::Triangulator {
                "Triangulator"
            } else {
                "Remote"
            };
            if !valid(freq) {
                format!("Wireless {base}")
            } else if let Some(name) = book.name(freq) {
                name.to_string()
            } else if let Some(colour) = book.colour(freq) {
                format!("{} {base} {freq}", colour_title(colour))
            } else {
                format!("{base} {freq}")
            }
        }
    }
}

pub fn set_name_message(result: Result<(), NameError>) -> &'static str {
    match result {
        Ok(()) => "Name set.",
        Err(NameError::Freq) => "Invalid Frequency.",
        Err(NameError::Invalid) => "Invalid name.",
        Err(NameError::Taken) => "That name is already used.",
    }
}

fn reply(message: &str) -> Answer {
    Answer {
        lines: vec![message.to_string()],
        told_player: None,
    }
}

pub fn command(book: &mut Book, issuer: &str, args: &[&str]) -> Answer {
    let Some((&sub, rest)) = args.split_first() else {
        return reply("Invalid number of parameters.");
    };
    match sub {
        "scan" => scan(book, issuer, rest),
        "jam" => jam(book, issuer, rest, true),
        "open" => jam(book, issuer, rest, false),
        "get" => get(book, rest),
        "set" => set(book, rest),
        "private" => private(book, rest),
        "help" => help(rest),
        _ => reply("No such parameter."),
    }
}

fn scan(book: &Book, issuer: &str, rest: &[&str]) -> Answer {
    let target = match rest {
        [] => issuer,
        [player] => *player,
        _ => return reply("Invalid number of parameters."),
    };
    if target.is_empty() {
        return reply("No such Player.");
    }
    let spans = runs((book.public_limit + 1..=MAX_FREQ).filter(|freq| book.may_use(target, *freq)));
    if spans.is_empty() {
        return reply(&format!(
            "{target} can only broadcast on public frequencies."
        ));
    }
    let text = spans
        .iter()
        .map(|(start, end)| span(*start, *end))
        .collect::<Vec<_>>()
        .join(", ");
    reply(&format!("{target} can broadcast on frequencies {text}."))
}

fn range_arg(book: &Book, text: &str) -> Option<(u16, u16)> {
    match text {
        "all" => Some((1, MAX_FREQ)),
        "default" => parse_range(&format!("{}-{MAX_FREQ}", book.shared_limit + 1)),
        _ => parse_range(text),
    }
}

fn jam(book: &mut Book, issuer: &str, rest: &[&str], jammed: bool) -> Answer {
    let (target, range) = match rest {
        [range] => (issuer, *range),
        [player, range] => (*player, *range),
        _ => return reply("Invalid number of parameters."),
    };
    if target.is_empty() {
        return reply("No such Player.");
    }
    let Some((start, end)) = range_arg(book, range) else {
        return reply("Invalid Frequency Range.");
    };
    let start = start.max(book.public_limit + 1);
    if start > end {
        return reply("You can't jam someone from public frequencies.");
    }
    book.set_jam(target, start, end, jammed);
    let what = if start == end {
        format!("frequency {start}")
    } else {
        format!("frequencies {start}-{end}")
    };
    let verb = if jammed { "jammed from" } else { "granted" };
    Answer {
        lines: vec![format!("{target} {verb} {what}.")],
        told_player: Some(target.to_string()),
    }
}

fn get(book: &Book, rest: &[&str]) -> Answer {
    match rest {
        ["public"] => reply(&format!("Public frequencies: 1-{}.", book.public_limit)),
        ["shared"] => {
            if book.shared_limit > book.public_limit {
                reply(&format!(
                    "Shared frequencies: {}-{}.",
                    book.public_limit + 1,
                    book.shared_limit
                ))
            } else {
                reply("There are no shared frequencies.")
            }
        }
        ["private"] => reply(&format!("Private quota: {}.", book.private_quota)),
        _ => reply("Invalid param"),
    }
}

fn set(book: &mut Book, rest: &[&str]) -> Answer {
    let [kind, value] = rest else {
        return reply("Invalid number of parameters.");
    };
    let Ok(n) = value.parse::<u32>() else {
        return reply("Invalid Value.");
    };
    let small = u16::try_from(n).unwrap_or(u16::MAX);
    match *kind {
        "public" => {
            if book.set_public(small) {
                reply(&format!("Public frequencies set to {n}."))
            } else {
                reply("Invalid Frequency.")
            }
        }
        "shared" => {
            if book.set_shared(small) {
                reply(&format!("Shared frequencies set to {n}."))
            } else {
                reply("Invalid Frequency.")
            }
        }
        "private" => {
            if book.set_quota(small) {
                reply(&format!("Private quota set to {n}."))
            } else {
                reply("Invalid Quantity.")
            }
        }
        _ => reply("Invalid param"),
    }
}

fn list_private(book: &Book, who: Option<&str>) -> Answer {
    let mut groups: BTreeMap<String, Vec<u16>> = BTreeMap::new();
    for (freq, owner) in &book.owners {
        let wanted = match who {
            Some(name) => owner.eq_ignore_ascii_case(name),
            None => true,
        };
        if wanted {
            groups.entry(owner.clone()).or_default().push(*freq);
        }
    }
    if groups.is_empty() {
        return reply("There are no private frequencies.");
    }
    let lines = groups
        .iter()
        .map(|(owner, freqs)| {
            let list = freqs
                .iter()
                .map(u16::to_string)
                .collect::<Vec<_>>()
                .join(", ");
            format!("{owner}: {list}")
        })
        .collect();
    Answer {
        lines,
        told_player: None,
    }
}

fn private(book: &mut Book, rest: &[&str]) -> Answer {
    match rest {
        [] => reply("Invalid number of parameters."),
        ["clear", what] => clear_private(book, what),
        [one] if *one == "all" => list_private(book, None),
        [one] if !one.is_empty() && one.chars().all(|c| c.is_ascii_digit()) => {
            let freq = one.parse::<u16>().unwrap_or(0);
            if !valid(freq) {
                return reply("Invalid Frequency.");
            }
            match book.owner(freq) {
                Some(owner) => reply(&format!("Frequency {freq} is owned by {owner}.")),
                None => reply(&format!("Frequency {freq} is not private.")),
            }
        }
        [name] => list_private(book, Some(*name)),
        [name, freq] => {
            let freq = freq.parse::<u16>().unwrap_or(0);
            match book.set_owner(freq, name) {
                Ok(()) => reply(&format!("Frequency {freq} is now owned by {name}.")),
                Err(OwnerError::Freq) => reply("Invalid Frequency."),
                Err(OwnerError::Public) => reply(&format!("Frequency {freq} is public.")),
                Err(OwnerError::Player) => reply("Invalid Value."),
                Err(OwnerError::Quota) => reply(&format!(
                    "{name} already has the maximum of {} private frequencies.",
                    book.private_quota
                )),
            }
        }
        _ => reply("Invalid number of parameters."),
    }
}

fn clear_private(book: &mut Book, what: &str) -> Answer {
    if what == "all" {
        if book.owners.is_empty() {
            return reply("There are no private frequencies.");
        }
        book.owners.clear();
        return reply("All private frequencies are cleared.");
    }
    if !what.is_empty() && what.chars().all(|c| c.is_ascii_digit()) {
        let freq = what.parse::<u16>().unwrap_or(0);
        if !valid(freq) {
            return reply("Invalid Frequency.");
        }
        if freq <= book.public_limit {
            return reply(&format!("Frequency {freq} is public anyway."));
        }
        if book.clear_owner(freq) {
            return reply(&format!("Frequency {freq} is no longer private."));
        }
        return reply(&format!("Frequency {freq} isn't private."));
    }
    let before = book.owners.len();
    book.owners
        .retain(|_, owner| !owner.eq_ignore_ascii_case(what));
    let removed = before - book.owners.len();
    if removed == 0 {
        return reply(&format!("{what} doesn't own any private frequencies."));
    }
    reply(&format!(
        "{what} no longer owns {removed} private frequencies."
    ))
}

fn usage(sub: &str) -> Option<&'static str> {
    Some(match sub {
        "scan" => "/freq scan [player]: lists the frequencies a player can broadcast on, above the public range.",
        "jam" => "/freq jam [player] <n|a-b|all|default>: jams frequencies for a player.",
        "open" => "/freq open [player] <n|a-b|all|default>: grants jammed frequencies back.",
        "get" => "/freq get <public|shared|private>",
        "set" => "/freq set <public|shared|private> <n>",
        "private" => "/freq private <name|all|freq> | <name> <freq> | clear <freq|name|all>",
        "help" => "/freq help [sub-command]",
        _ => return None,
    })
}

fn help(rest: &[&str]) -> Answer {
    match rest {
        [] => reply("Sub-commands: scan, jam, open, get, set, private, help."),
        [sub] => match usage(sub) {
            Some(text) => reply(text),
            None => reply("No such parameter."),
        },
        _ => reply("Invalid number of parameters."),
    }
}
