//! Splits Lua 5.1 source into tokens.

use super::value::Str;

#[derive(Debug, Clone, PartialEq)]
pub enum Tok {
    Name(Str),
    Str(Str),
    Num(f64),
    /// A keyword or a sign, as it is written.
    Sign(&'static str),
    End,
}

const KEYWORDS: [&str; 21] = [
    "and", "break", "do", "else", "elseif", "end", "false", "for", "function", "if", "in", "local",
    "nil", "not", "or", "repeat", "return", "then", "true", "until", "while",
];
/// Longest first: the first that fits is taken.
const SIGNS: [&str; 26] = [
    "...", "..", "==", "~=", "<=", ">=", "+", "-", "*", "/", "%", "^", "#", "<", ">", "=", "(",
    ")", "{", "}", "[", "]", ";", ":", ",", ".",
];

/// The number a text spells (`tonumber`): spaces around it are allowed, `0x` makes it hexadecimal.
pub fn number(text: &[u8]) -> Option<f64> {
    let text = std::str::from_utf8(text).ok()?;
    let text = text.trim_matches(|c: char| c.is_ascii_whitespace() || c == '\x0b');
    let (minus, digits) = match text.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, text),
    };
    let value = match digits
        .strip_prefix("0x")
        .or_else(|| digits.strip_prefix("0X"))
    {
        Some(hex) if !hex.is_empty() && hex.bytes().all(|b| b.is_ascii_hexdigit()) => {
            hex.bytes().fold(0.0, |n, b| {
                n * 16.0 + f64::from((b as char).to_digit(16).unwrap_or(0))
            })
        }
        Some(_) => return None,
        // Rust also reads "inf", "nan" and "+1".
        None if digits
            .bytes()
            .next()
            .is_some_and(|b| b.is_ascii_digit() || b == b'.')
            && digits
                .bytes()
                .all(|b| b.is_ascii_digit() || matches!(b, b'.' | b'e' | b'E' | b'+' | b'-')) =>
        {
            digits.parse().ok()?
        }
        None => return None,
    };
    Some(if minus { -value } else { value })
}

pub struct Lexer<'a> {
    src: &'a [u8],
    at: usize,
    pub line: u32,
}

impl<'a> Lexer<'a> {
    pub fn new(src: &'a [u8]) -> Self {
        let mut lexer = Self {
            src,
            at: 0,
            line: 1,
        };
        // A first line that starts with # is not Lua.
        if src.first() == Some(&b'#') {
            lexer.skip_line();
        }
        lexer
    }

    fn peek(&self, ahead: usize) -> u8 {
        self.src.get(self.at + ahead).copied().unwrap_or(0)
    }

    fn skip_line(&mut self) {
        while self.at < self.src.len() && self.src[self.at] != b'\n' {
            self.at += 1;
        }
    }

    /// The number of `=` in an opening long bracket at the cursor.
    fn long_bracket(&self) -> Option<usize> {
        let level = self.src[self.at + 1..]
            .iter()
            .take_while(|b| **b == b'=')
            .count();
        (self.peek(level + 1) == b'[').then_some(level)
    }

    fn long(&mut self, level: usize, what: &str) -> Result<Vec<u8>, String> {
        self.at += level + 2;
        if self.peek(0) == b'\r' {
            self.at += 1;
        }
        if self.peek(0) == b'\n' {
            self.at += 1;
            self.line += 1;
        }
        let close: Vec<u8> = [&b"]"[..], &b"=".repeat(level), b"]"].concat();
        let from = self.at;
        while self.at < self.src.len() {
            if self.src[self.at..].starts_with(&close) {
                let body = self.src[from..self.at].to_vec();
                self.at += close.len();
                return Ok(body);
            }
            if self.src[self.at] == b'\n' {
                self.line += 1;
            }
            self.at += 1;
        }
        Err(format!("unfinished long {what}"))
    }

    pub fn next(&mut self) -> Result<Tok, String> {
        loop {
            match self.peek(0) {
                0 if self.at >= self.src.len() => return Ok(Tok::End),
                b'\n' => {
                    self.line += 1;
                    self.at += 1;
                }
                b' ' | b'\t' | b'\r' | 0x0b | 0x0c => self.at += 1,
                b'-' if self.peek(1) == b'-' => {
                    self.at += 2;
                    match (self.peek(0) == b'[')
                        .then(|| self.long_bracket())
                        .flatten()
                    {
                        Some(level) => {
                            self.long(level, "comment")?;
                        }
                        None => self.skip_line(),
                    }
                }
                _ => break,
            }
        }
        let first = self.peek(0);
        if first.is_ascii_alphabetic() || first == b'_' {
            let word = self.take(|b| b.is_ascii_alphanumeric() || b == b'_');
            return Ok(match KEYWORDS.iter().find(|k| k.as_bytes() == word) {
                Some(keyword) => Tok::Sign(keyword),
                None => Tok::Name(word.into()),
            });
        }
        if first.is_ascii_digit() || (first == b'.' && self.peek(1).is_ascii_digit()) {
            let from = self.at;
            while self.peek(0).is_ascii_alphanumeric()
                || matches!(self.peek(0), b'.' | b'_')
                || (matches!(self.peek(0), b'+' | b'-')
                    && matches!(self.src[self.at - 1], b'e' | b'E')
                    && !self.src[from..self.at].starts_with(b"0x"))
            {
                self.at += 1;
            }
            return number(&self.src[from..self.at])
                .map(Tok::Num)
                .ok_or_else(|| "malformed number".into());
        }
        if first == b'"' || first == b'\'' {
            return self.quoted(first).map(|t| Tok::Str(t.into()));
        }
        if first == b'[' {
            if let Some(level) = self.long_bracket() {
                return self.long(level, "string").map(|t| Tok::Str(t.into()));
            }
        }
        match SIGNS
            .iter()
            .find(|sign| self.src[self.at..].starts_with(sign.as_bytes()))
        {
            Some(sign) => {
                self.at += sign.len();
                Ok(Tok::Sign(sign))
            }
            None => Err("unexpected symbol".into()),
        }
    }

    fn take(&mut self, wanted: impl Fn(u8) -> bool) -> &'a [u8] {
        let from = self.at;
        while self.at < self.src.len() && wanted(self.src[self.at]) {
            self.at += 1;
        }
        &self.src[from..self.at]
    }

    fn quoted(&mut self, quote: u8) -> Result<Vec<u8>, String> {
        self.at += 1;
        let mut out = Vec::new();
        loop {
            if self.at >= self.src.len() || self.peek(0) == b'\n' {
                return Err("unfinished string".into());
            }
            let b = self.peek(0);
            self.at += 1;
            if b == quote {
                return Ok(out);
            }
            if b != b'\\' {
                out.push(b);
                continue;
            }
            let escaped = self.peek(0);
            self.at += 1;
            out.push(match escaped {
                b'a' => 7,
                b'b' => 8,
                b'f' => 12,
                b'n' => b'\n',
                b'r' => b'\r',
                b't' => b'\t',
                b'v' => 11,
                b'\n' => {
                    self.line += 1;
                    b'\n'
                }
                b'0'..=b'9' => {
                    let mut code = u32::from(escaped - b'0');
                    for _ in 0..2 {
                        if self.peek(0).is_ascii_digit() {
                            code = code * 10 + u32::from(self.peek(0) - b'0');
                            self.at += 1;
                        }
                    }
                    u8::try_from(code).map_err(|_| "escape sequence too large".to_string())?
                }
                other => other,
            });
        }
    }
}
