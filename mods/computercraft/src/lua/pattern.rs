//! Lua patterns (`lstrlib.c`).

const MAX_CAPTURES: usize = 32;
/// Nested tries of the matcher, which uses the Rust stack for them.
const MAX_DEPTH: u32 = 200;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Capture {
    Open(usize),
    Span(usize, usize),
    Position(usize),
}

type Res<T> = Result<T, String>;

pub struct Matcher<'a> {
    text: &'a [u8],
    pattern: &'a [u8],
    pub captures: Vec<Capture>,
    depth: u32,
    /// Steps left: a pattern can take a time that grows without end.
    pub steps: i64,
}

impl<'a> Matcher<'a> {
    pub fn new(text: &'a [u8], pattern: &'a [u8], steps: i64) -> Self {
        Self {
            text,
            pattern,
            captures: Vec::new(),
            depth: 0,
            steps,
        }
    }

    /// Matches the whole pattern at `at`; the end of the match.
    pub fn at(&mut self, at: usize) -> Res<Option<usize>> {
        self.captures.clear();
        let start = usize::from(self.pattern.first() == Some(&b'^'));
        self.run(at, start)
    }

    /// The first match from `from` on.
    pub fn find(&mut self, from: usize) -> Res<Option<(usize, usize)>> {
        let anchored = self.pattern.first() == Some(&b'^');
        let mut at = from;
        while at <= self.text.len() {
            if let Some(end) = self.at(at)? {
                return Ok(Some((at, end)));
            }
            if anchored {
                break;
            }
            at += 1;
        }
        Ok(None)
    }

    fn run(&mut self, s: usize, p: usize) -> Res<Option<usize>> {
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            return Err("pattern too complex".into());
        }
        let result = self.go(s, p);
        self.depth -= 1;
        result
    }

    fn go(&mut self, mut s: usize, mut p: usize) -> Res<Option<usize>> {
        loop {
            self.steps -= 1;
            if self.steps <= 0 {
                return Err("pattern too complex".into());
            }
            let Some(&first) = self.pattern.get(p) else {
                return Ok(Some(s));
            };
            match first {
                b'(' => {
                    let position = self.pattern.get(p + 1) == Some(&b')');
                    if self.captures.len() >= MAX_CAPTURES {
                        return Err("too many captures".into());
                    }
                    self.captures.push(if position {
                        Capture::Position(s)
                    } else {
                        Capture::Open(s)
                    });
                    let kept = self.captures.len();
                    let end = self.run(s, p + 1 + usize::from(position))?;
                    if end.is_none() {
                        self.captures.truncate(kept - 1);
                    }
                    return Ok(end);
                }
                b')' => {
                    let open = |c: &Capture| matches!(c, Capture::Open(_));
                    let Some(i) = self.captures.iter().rposition(open) else {
                        return Err("invalid pattern capture".into());
                    };
                    let before = self.captures[i];
                    if let Capture::Open(from) = before {
                        self.captures[i] = Capture::Span(from, s);
                    }
                    let end = self.run(s, p + 1)?;
                    if end.is_none() {
                        self.captures[i] = before;
                    }
                    return Ok(end);
                }
                b'$' if p + 1 == self.pattern.len() => {
                    return Ok((s == self.text.len()).then_some(s));
                }
                b'%' if self.pattern.get(p + 1) == Some(&b'b') => {
                    let (Some(&open), Some(&close)) =
                        (self.pattern.get(p + 2), self.pattern.get(p + 3))
                    else {
                        return Err("unbalanced pattern".into());
                    };
                    match self.balance(s, open, close) {
                        Some(end) => (s, p) = (end, p + 4),
                        None => return Ok(None),
                    }
                    continue;
                }
                b'%' if self.pattern.get(p + 1) == Some(&b'f') => {
                    if self.pattern.get(p + 2) != Some(&b'[') {
                        return Err("Missing [ after %f in pattern".into());
                    }
                    let end = self.class_end(p + 2)?;
                    let before = s.checked_sub(1).map_or(0, |i| self.text[i]);
                    let after = self.text.get(s).copied().unwrap_or(0);
                    if self.in_set(before, p + 2, end) || !self.in_set(after, p + 2, end) {
                        return Ok(None);
                    }
                    p = end;
                    continue;
                }
                b'%' if self.pattern.get(p + 1).is_some_and(u8::is_ascii_digit) => {
                    let i = (self.pattern[p + 1] - b'0') as usize;
                    let Some(Capture::Span(from, to)) =
                        i.checked_sub(1).and_then(|i| self.captures.get(i)).copied()
                    else {
                        return Err("invalid capture index".into());
                    };
                    if !self.text[s..].starts_with(&self.text[from..to]) {
                        return Ok(None);
                    }
                    (s, p) = (s + to - from, p + 2);
                    continue;
                }
                _ => {}
            }
            let end = self.class_end(p)?;
            match self.pattern.get(end) {
                Some(b'?') => {
                    if self.single(s, p, end) {
                        if let Some(found) = self.run(s + 1, end + 1)? {
                            return Ok(Some(found));
                        }
                    }
                    p = end + 1;
                }
                Some(b'*') => return self.longest(s, p, end),
                Some(b'+') => {
                    return if self.single(s, p, end) {
                        self.longest(s + 1, p, end)
                    } else {
                        Ok(None)
                    }
                }
                Some(b'-') => loop {
                    if let Some(found) = self.run(s, end + 1)? {
                        return Ok(Some(found));
                    }
                    if !self.single(s, p, end) {
                        return Ok(None);
                    }
                    s += 1;
                    self.steps -= 1;
                },
                _ => {
                    if !self.single(s, p, end) {
                        return Ok(None);
                    }
                    (s, p) = (s + 1, end);
                }
            }
        }
    }

    fn longest(&mut self, s: usize, p: usize, end: usize) -> Res<Option<usize>> {
        let mut n = 0;
        while self.single(s + n, p, end) {
            n += 1;
        }
        self.steps -= n as i64;
        loop {
            if let Some(found) = self.run(s + n, end + 1)? {
                return Ok(Some(found));
            }
            if n == 0 {
                return Ok(None);
            }
            n -= 1;
        }
    }

    fn balance(&mut self, s: usize, open: u8, close: u8) -> Option<usize> {
        if self.text.get(s) != Some(&open) {
            return None;
        }
        let mut depth = 1;
        for (i, &b) in self.text.iter().enumerate().skip(s + 1) {
            self.steps -= 1;
            if b == close {
                depth -= 1;
                if depth == 0 {
                    return Some(i + 1);
                }
            } else if b == open {
                depth += 1;
            }
        }
        None
    }

    /// Where the class that starts at `p` ends.
    fn class_end(&self, p: usize) -> Res<usize> {
        match self.pattern[p] {
            b'%' if p + 1 >= self.pattern.len() => Err("malformed pattern (ends with %)".into()),
            b'%' => Ok(p + 2),
            b'[' => {
                let mut at = p + 1 + usize::from(self.pattern.get(p + 1) == Some(&b'^'));
                // A ] that comes first is a character of the set.
                let mut first = true;
                loop {
                    match self.pattern.get(at) {
                        None => return Err("malformed pattern (missing ])".into()),
                        Some(b']') if !first => return Ok(at + 1),
                        Some(b'%') => at += 2,
                        Some(_) => at += 1,
                    }
                    first = false;
                }
            }
            _ => Ok(p + 1),
        }
    }

    fn single(&self, s: usize, p: usize, end: usize) -> bool {
        let Some(&b) = self.text.get(s) else {
            return false;
        };
        match self.pattern[p] {
            b'.' => true,
            b'%' => class(b, self.pattern[p + 1]),
            b'[' => self.in_set(b, p, end),
            other => other == b,
        }
    }

    /// Whether `b` is in the set `[...]` from `p` to `end`.
    fn in_set(&self, b: u8, p: usize, end: usize) -> bool {
        let mut set = &self.pattern[p + 1..end - 1];
        let not = set.first() == Some(&b'^');
        if not {
            set = &set[1..];
        }
        let mut at = 0;
        while at < set.len() {
            let hit = if set[at] == b'%' && at + 1 < set.len() {
                at += 1;
                class(b, set[at])
            } else if at + 2 < set.len() && set[at + 1] == b'-' {
                at += 2;
                (set[at - 2]..=set[at]).contains(&b)
            } else {
                set[at] == b
            };
            if hit {
                return !not;
            }
            at += 1;
        }
        not
    }
}

fn class(b: u8, class: u8) -> bool {
    let hit = match class.to_ascii_lowercase() {
        b'a' => b.is_ascii_alphabetic(),
        b'c' => b.is_ascii_control(),
        b'd' => b.is_ascii_digit(),
        b'l' => b.is_ascii_lowercase(),
        b'p' => b.is_ascii_punctuation(),
        b's' => b.is_ascii_whitespace() || b == 0x0b,
        b'u' => b.is_ascii_uppercase(),
        b'w' => b.is_ascii_alphanumeric(),
        b'x' => b.is_ascii_hexdigit(),
        b'z' => b == 0,
        _ => return class == b,
    };
    hit != class.is_ascii_uppercase()
}
