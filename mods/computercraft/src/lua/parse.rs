//! Lua 5.1 source to syntax tree (`LexState`), with every name resolved to a local, an upvalue or a global.

use super::ast::*;
use super::lex::{Lexer, Tok};
use super::value::Str;

/// Nested blocks and expressions deeper than this are refused (LUAI_MAXCCALLS).
const MAX_DEPTH: usize = 200;
/// The tallest expression: a long `a+a+a..` is a tall tree, which the compiler walks by recursion.
const MAX_HEIGHT: u32 = 600;

/// One function being read: its locals in scope, innermost last, and its upvalues by name.
#[derive(Default)]
struct Scope {
    names: Vec<(Str, usize)>,
    captured: Vec<bool>,
    ups: Vec<(Str, UpSource)>,
    vararg: bool,
    loops: usize,
}

pub struct Parser<'a> {
    lexer: Lexer<'a>,
    tok: Tok,
    /// The line of `tok`, and of the token before it.
    line: u32,
    last_line: u32,
    ahead: Option<(Tok, u32)>,
    scopes: Vec<Scope>,
    depth: usize,
    /// The height of the tallest expression of the function being read.
    tallest: u32,
    chunk: String,
}

type Res<T> = Result<T, String>;

/// Reads a chunk named `name`; the error text is the original's (`[string "name"]:line: message`).
pub fn parse(src: &[u8], name: &str) -> Res<Func> {
    let mut parser = Parser {
        lexer: Lexer::new(src),
        tok: Tok::End,
        line: 1,
        last_line: 1,
        ahead: None,
        scopes: vec![Scope {
            vararg: true,
            ..Scope::default()
        }],
        depth: 0,
        tallest: 0,
        chunk: chunk_id(name),
    };
    parser.advance()?;
    let body = parser.block()?;
    if parser.tok != Tok::End {
        return Err(parser.error("'<eof>' expected"));
    }
    let scope = parser.scopes.pop().unwrap_or_default();
    Ok(Func {
        height: 0,
        params: Vec::new(),
        vararg: true,
        body,
        captured: scope.captured,
        ups: Vec::new(),
        line: 0,
    })
}

/// `LexState.chunkid`.
fn chunk_id(name: &str) -> String {
    if let Some(name) = name.strip_prefix('=') {
        return name.into();
    }
    let (head, tail) = match name.strip_prefix('@') {
        Some(file) => (file.to_string(), ""),
        None => (format!("[string \"{name}"), "\"]"),
    };
    if head.len() + tail.len() <= 80 {
        return head + tail;
    }
    let mut cut = 80 - tail.len() - 3;
    while !head.is_char_boundary(cut) {
        cut -= 1;
    }
    format!("{}...{tail}", &head[..cut])
}

/// How tightly an operator binds to its left and right.
fn binding(sign: &str) -> Option<(BinOp, u8, u8)> {
    Some(match sign {
        "or" => (BinOp::Or, 1, 1),
        "and" => (BinOp::And, 2, 2),
        "<" => (BinOp::Lt, 3, 3),
        ">" => (BinOp::Gt, 3, 3),
        "<=" => (BinOp::Le, 3, 3),
        ">=" => (BinOp::Ge, 3, 3),
        "~=" => (BinOp::Ne, 3, 3),
        "==" => (BinOp::Eq, 3, 3),
        ".." => (BinOp::Concat, 5, 4),
        "+" => (BinOp::Add, 6, 6),
        "-" => (BinOp::Sub, 6, 6),
        "*" => (BinOp::Mul, 7, 7),
        "/" => (BinOp::Div, 7, 7),
        "%" => (BinOp::Mod, 7, 7),
        "^" => (BinOp::Pow, 10, 9),
        _ => return None,
    })
}
const UNARY: u8 = 8;

impl Parser<'_> {
    fn error(&self, message: &str) -> String {
        format!("{}:{}: {message}", self.chunk, self.line)
    }

    fn advance(&mut self) -> Res<()> {
        self.last_line = self.line;
        (self.tok, self.line) = match self.ahead.take() {
            Some(next) => next,
            None => self.read()?,
        };
        Ok(())
    }

    fn read(&mut self) -> Res<(Tok, u32)> {
        match self.lexer.next() {
            Ok(tok) => Ok((tok, self.lexer.line)),
            Err(message) => {
                self.line = self.lexer.line;
                Err(self.error(&message))
            }
        }
    }

    fn is(&self, sign: &str) -> bool {
        matches!(self.tok, Tok::Sign(s) if s == sign)
    }

    fn accept(&mut self, sign: &str) -> Res<bool> {
        let there = self.is(sign);
        if there {
            self.advance()?;
        }
        Ok(there)
    }

    fn expect(&mut self, sign: &str) -> Res<()> {
        if self.accept(sign)? {
            return Ok(());
        }
        Err(self.error(&format!("'{sign}' expected")))
    }

    /// Expects what closes `open`, which stood on `line`.
    fn close(&mut self, sign: &str, open: &str, line: u32) -> Res<()> {
        if self.accept(sign)? {
            return Ok(());
        }
        Err(self.error(&if line == self.line {
            format!("'{sign}' expected")
        } else {
            format!("'{sign}' expected (to close '{open}' at line {line})")
        }))
    }

    fn name(&mut self) -> Res<Str> {
        match std::mem::replace(&mut self.tok, Tok::End) {
            Tok::Name(name) => {
                self.advance()?;
                Ok(name)
            }
            other => {
                self.tok = other;
                Err(self.error("<name> expected"))
            }
        }
    }

    fn deeper(&mut self) -> Res<()> {
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            return Err(self.error("chunk has too many syntax levels"));
        }
        Ok(())
    }

    fn node(&mut self, line: u32, kind: ExprKind) -> Expr {
        let tall = |list: &[Expr]| list.iter().map(|e| e.height).max().unwrap_or(0);
        let below = match &kind {
            ExprKind::Index(a, b) | ExprKind::Bin(_, a, b) => a.height.max(b.height),
            ExprKind::Call(f, args) | ExprKind::Method(f, _, args) => f.height.max(tall(args)),
            ExprKind::Un(_, e) | ExprKind::Paren(e) => e.height,
            ExprKind::Table(fields) => fields
                .iter()
                .map(|f| match f {
                    Field::Item(e) => e.height,
                    Field::Pair(a, b) => a.height.max(b.height),
                })
                .max()
                .unwrap_or(0),
            ExprKind::Function(func) => func.height,
            _ => 0,
        };
        self.tallest = self.tallest.max(below + 1);
        Expr {
            line,
            kind,
            height: below + 1,
        }
    }

    fn index(&mut self, of: Expr, key: Str, line: u32) -> Expr {
        let key = self.node(line, ExprKind::Str(key));
        self.node(line, ExprKind::Index(Box::new(of), Box::new(key)))
    }

    fn not_too_tall(&self, expr: &Expr) -> Res<()> {
        if expr.height > MAX_HEIGHT {
            return Err(self.error("chunk has too many syntax levels"));
        }
        Ok(())
    }

    fn scope(&mut self) -> &mut Scope {
        self.scopes.last_mut().expect("a function is being read")
    }

    fn declare(&mut self, name: Str) -> usize {
        let scope = self.scope();
        scope.captured.push(false);
        let id = scope.captured.len() - 1;
        scope.names.push((name, id));
        id
    }

    fn resolve(&mut self, name: Str) -> ExprKind {
        let top = self.scopes.len() - 1;
        if let Some(id) = self.local_in(top, &name) {
            return ExprKind::Local(id);
        }
        match self.up_in(top, &name) {
            Some(up) => ExprKind::Up(up),
            None => ExprKind::Global(name),
        }
    }

    fn local_in(&self, scope: usize, name: &Str) -> Option<usize> {
        let names = &self.scopes[scope].names;
        names.iter().rev().find(|n| n.0 == *name).map(|n| n.1)
    }

    /// The upvalue `name` of a function, made when a function around it has such a local.
    fn up_in(&mut self, scope: usize, name: &Str) -> Option<usize> {
        // An upvalue of that name may be another variable: shadowed since. The source tells them apart.
        let outer = scope.checked_sub(1)?;
        let source = match self.local_in(outer, name) {
            Some(id) => {
                self.scopes[outer].captured[id] = true;
                UpSource::Local(id)
            }
            None => UpSource::Up(self.up_in(outer, name)?),
        };
        let ups = &mut self.scopes[scope].ups;
        let same = |up: &(Str, UpSource)| match (up.1, source) {
            (UpSource::Local(a), UpSource::Local(b)) | (UpSource::Up(a), UpSource::Up(b)) => a == b,
            _ => false,
        };
        Some(ups.iter().position(same).unwrap_or_else(|| {
            ups.push((name.clone(), source));
            ups.len() - 1
        }))
    }

    /// Whether a block ends here.
    fn at_end(&self) -> bool {
        self.tok == Tok::End
            || ["end", "else", "elseif", "until"]
                .iter()
                .any(|s| self.is(s))
    }

    /// A block whose locals end with it.
    fn block(&mut self) -> Res<Vec<Stat>> {
        let names = self.scope().names.len();
        let body = self.open_block()?;
        self.scope().names.truncate(names);
        Ok(body)
    }

    fn open_block(&mut self) -> Res<Vec<Stat>> {
        self.deeper()?;
        let mut out = Vec::new();
        while !self.at_end() {
            let last = self.is("return") || self.is("break");
            out.push(self.statement()?);
            self.accept(";")?;
            if last {
                break;
            }
        }
        self.depth -= 1;
        Ok(out)
    }

    fn statement(&mut self) -> Res<Stat> {
        let line = self.line;
        let Tok::Sign(sign) = self.tok else {
            return self.expression_statement();
        };
        match sign {
            "if" => {
                let mut arms = Vec::new();
                let mut other = None;
                self.advance()?;
                loop {
                    let test = self.expr()?;
                    self.expect("then")?;
                    arms.push((test, self.block()?));
                    if self.accept("elseif")? {
                        continue;
                    }
                    if self.accept("else")? {
                        other = Some(self.block()?);
                    }
                    self.close("end", "if", line)?;
                    return Ok(Stat::If(arms, other));
                }
            }
            "while" => {
                self.advance()?;
                let test = self.expr()?;
                self.expect("do")?;
                let body = self.looped()?;
                self.close("end", "while", line)?;
                Ok(Stat::While(test, body))
            }
            "do" => {
                self.advance()?;
                let body = self.block()?;
                self.close("end", "do", line)?;
                Ok(Stat::Do(body))
            }
            "for" => self.for_statement(line),
            "repeat" => {
                self.advance()?;
                let names = self.scope().names.len();
                self.scope().loops += 1;
                let body = self.open_block()?;
                self.scope().loops -= 1;
                self.close("until", "repeat", line)?;
                // The test sees the body's locals.
                let test = self.expr()?;
                self.scope().names.truncate(names);
                Ok(Stat::Repeat(body, test))
            }
            "function" => {
                self.advance()?;
                let name = self.name()?;
                let kind = self.resolve(name);
                let mut target = self.node(line, kind);
                let mut method = false;
                while !method && (self.is(".") || self.is(":")) {
                    method = self.is(":");
                    self.advance()?;
                    let key = self.name()?;
                    target = self.index(target, key, line);
                }
                let func = self.function(line, method)?;
                let value = self.node(line, ExprKind::Function(Box::new(func)));
                Ok(Stat::Assign(vec![target], vec![value]))
            }
            "local" => {
                self.advance()?;
                if self.accept("function")? {
                    let name = self.name()?;
                    let id = self.declare(name);
                    return Ok(Stat::LocalFunction(
                        id,
                        Box::new(self.function(line, false)?),
                    ));
                }
                let mut names = vec![self.name()?];
                while self.accept(",")? {
                    names.push(self.name()?);
                }
                let values = if self.accept("=")? {
                    self.list()?
                } else {
                    Vec::new()
                };
                let ids = names.into_iter().map(|n| self.declare(n)).collect();
                Ok(Stat::Local(ids, values))
            }
            "return" => {
                self.advance()?;
                let values = if self.at_end() || self.is(";") {
                    Vec::new()
                } else {
                    self.list()?
                };
                Ok(Stat::Return(values, line))
            }
            "break" => {
                self.advance()?;
                if self.scope().loops == 0 {
                    return Err(self.error("no loop to break"));
                }
                Ok(Stat::Break)
            }
            _ => self.expression_statement(),
        }
    }

    fn looped(&mut self) -> Res<Vec<Stat>> {
        self.scope().loops += 1;
        let body = self.block()?;
        self.scope().loops -= 1;
        Ok(body)
    }

    fn for_statement(&mut self, line: u32) -> Res<Stat> {
        self.advance()?;
        let mut names = vec![self.name()?];
        let scope = self.scope().names.len();
        if self.accept("=")? {
            let from = self.expr()?;
            self.expect(",")?;
            let to = self.expr()?;
            let step = if self.accept(",")? {
                Some(self.expr()?)
            } else {
                None
            };
            self.expect("do")?;
            let id = self.declare(names.remove(0));
            let body = self.looped()?;
            self.scope().names.truncate(scope);
            self.close("end", "for", line)?;
            return Ok(Stat::For(id, from, to, step, body, line));
        }
        if !self.is(",") && !self.is("in") {
            return Err(self.error("'=' or 'in' expected"));
        }
        while self.accept(",")? {
            names.push(self.name()?);
        }
        self.expect("in")?;
        let values = self.list()?;
        self.expect("do")?;
        let ids = names.into_iter().map(|n| self.declare(n)).collect();
        let body = self.looped()?;
        self.scope().names.truncate(scope);
        self.close("end", "for", line)?;
        Ok(Stat::ForIn(ids, values, body, line))
    }

    /// The parameters and body after `function`.
    fn function(&mut self, line: u32, method: bool) -> Res<Func> {
        self.scopes.push(Scope::default());
        let outside = std::mem::take(&mut self.tallest);
        let mut params = Vec::new();
        if method {
            params.push(self.declare(b"self".as_slice().into()));
        }
        self.expect("(")?;
        while !self.is(")") {
            if self.accept("...")? {
                self.scope().vararg = true;
                break;
            }
            let name = match &self.tok {
                Tok::Name(_) => self.name()?,
                _ => return Err(self.error("<name> or '...' expected")),
            };
            params.push(self.declare(name));
            if !self.is(")") {
                self.expect(",")?;
                if self.is(")") {
                    return Err(self.error("<name> or '...' expected"));
                }
            }
        }
        self.expect(")")?;
        let body = self.block()?;
        self.close("end", "function", line)?;
        let scope = self.scopes.pop().unwrap_or_default();
        let height = std::mem::replace(&mut self.tallest, outside);
        Ok(Func {
            height,
            params,
            vararg: scope.vararg,
            body,
            captured: scope.captured,
            ups: scope.ups.into_iter().map(|up| up.1).collect(),
            line,
        })
    }

    fn expression_statement(&mut self) -> Res<Stat> {
        let first = self.suffixed()?;
        if matches!(first.kind, ExprKind::Call(..) | ExprKind::Method(..)) {
            return Ok(Stat::Call(first));
        }
        let mut targets = vec![first];
        while self.accept(",")? {
            targets.push(self.suffixed()?);
        }
        let settable = |e: &Expr| {
            matches!(
                e.kind,
                ExprKind::Local(_) | ExprKind::Up(_) | ExprKind::Global(_) | ExprKind::Index(..)
            )
        };
        if !targets.iter().all(settable) {
            return Err(self.error("syntax error"));
        }
        self.expect("=")?;
        Ok(Stat::Assign(targets, self.list()?))
    }

    fn list(&mut self) -> Res<Vec<Expr>> {
        let mut out = vec![self.expr()?];
        while self.accept(",")? {
            out.push(self.expr()?);
        }
        Ok(out)
    }

    fn expr(&mut self) -> Res<Expr> {
        self.binary(0)
    }

    fn binary(&mut self, limit: u8) -> Res<Expr> {
        self.deeper()?;
        let line = self.line;
        let unary = match self.tok {
            Tok::Sign("-") => Some(UnOp::Neg),
            Tok::Sign("not") => Some(UnOp::Not),
            Tok::Sign("#") => Some(UnOp::Len),
            _ => None,
        };
        let mut left = match unary {
            Some(op) => {
                self.advance()?;
                let of = self.binary(UNARY)?;
                let kind = match (op, &of.kind) {
                    (UnOp::Neg, ExprKind::Num(n)) => ExprKind::Num(-n),
                    _ => ExprKind::Un(op, Box::new(of)),
                };
                self.node(line, kind)
            }
            None => self.simple()?,
        };
        while let Tok::Sign(sign) = self.tok {
            let Some((op, _, r)) = binding(sign).filter(|b| b.1 > limit) else {
                break;
            };
            let line = self.line;
            self.advance()?;
            let right = self.binary(r)?;
            left = self.node(line, ExprKind::Bin(op, Box::new(left), Box::new(right)));
            self.not_too_tall(&left)?;
        }
        self.depth -= 1;
        Ok(left)
    }

    fn simple(&mut self) -> Res<Expr> {
        let line = self.line;
        let kind = match &self.tok {
            Tok::Num(n) => ExprKind::Num(*n),
            Tok::Str(text) => ExprKind::Str(text.clone()),
            Tok::Sign("nil") => ExprKind::Nil,
            Tok::Sign("true") => ExprKind::True,
            Tok::Sign("false") => ExprKind::False,
            Tok::Sign("...") => {
                if !self.scope().vararg {
                    return Err(self.error("cannot use '...' outside a vararg function"));
                }
                ExprKind::Vararg
            }
            Tok::Sign("{") => return self.table(),
            Tok::Sign("function") => {
                self.advance()?;
                let func = self.function(line, false)?;
                return Ok(self.node(line, ExprKind::Function(Box::new(func))));
            }
            _ => return self.suffixed(),
        };
        self.advance()?;
        Ok(self.node(line, kind))
    }

    fn table(&mut self) -> Res<Expr> {
        let line = self.line;
        self.expect("{")?;
        let mut fields = Vec::new();
        while !self.is("}") {
            if self.is("[") {
                self.advance()?;
                let key = self.expr()?;
                self.expect("]")?;
                self.expect("=")?;
                fields.push(Field::Pair(key, self.expr()?));
            } else if matches!(self.tok, Tok::Name(_)) && self.next_is("=")? {
                let line = self.line;
                let name = self.name()?;
                let key = self.node(line, ExprKind::Str(name));
                self.advance()?;
                fields.push(Field::Pair(key, self.expr()?));
            } else {
                fields.push(Field::Item(self.expr()?));
            }
            if !self.accept(",")? && !self.accept(";")? {
                break;
            }
        }
        self.close("}", "{", line)?;
        Ok(self.node(line, ExprKind::Table(fields)))
    }

    fn next_is(&mut self, sign: &str) -> Res<bool> {
        if self.ahead.is_none() {
            self.ahead = Some(self.read()?);
        }
        Ok(matches!(&self.ahead, Some((Tok::Sign(s), _)) if *s == sign))
    }

    /// A name or an expression in parentheses with the indexes and calls behind it.
    fn suffixed(&mut self) -> Res<Expr> {
        let line = self.line;
        let mut left = if self.accept("(")? {
            let inner = self.expr()?;
            self.close(")", "(", line)?;
            self.node(line, ExprKind::Paren(Box::new(inner)))
        } else if matches!(self.tok, Tok::Name(_)) {
            let name = self.name()?;
            let kind = self.resolve(name);
            self.node(line, kind)
        } else {
            return Err(self.error("unexpected symbol"));
        };
        loop {
            let line = self.line;
            left = match &self.tok {
                Tok::Sign(".") => {
                    self.advance()?;
                    let key = self.name()?;
                    self.index(left, key, line)
                }
                Tok::Sign("[") => {
                    self.advance()?;
                    let key = self.expr()?;
                    self.expect("]")?;
                    self.node(line, ExprKind::Index(Box::new(left), Box::new(key)))
                }
                Tok::Sign(":") => {
                    self.advance()?;
                    let name = self.name()?;
                    let args = self.args()?;
                    self.node(line, ExprKind::Method(Box::new(left), name, args))
                }
                Tok::Sign("(") | Tok::Sign("{") | Tok::Str(_) => {
                    if self.is("(") && self.line != self.last_line {
                        return Err(self.error("ambiguous syntax (function call x new statement)"));
                    }
                    let args = self.args()?;
                    self.node(line, ExprKind::Call(Box::new(left), args))
                }
                _ => return Ok(left),
            };
            self.not_too_tall(&left)?;
        }
    }

    fn args(&mut self) -> Res<Vec<Expr>> {
        let line = self.line;
        if let Tok::Str(text) = &self.tok {
            let kind = ExprKind::Str(text.clone());
            self.advance()?;
            return Ok(vec![self.node(line, kind)]);
        }
        if self.is("{") {
            return Ok(vec![self.table()?]);
        }
        if !self.is("(") {
            return Err(self.error("function arguments expected"));
        }
        self.advance()?;
        let args = if self.is(")") {
            Vec::new()
        } else {
            self.list()?
        };
        self.close(")", "(", line)?;
        Ok(args)
    }
}
