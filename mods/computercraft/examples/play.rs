//! Runs a computer without the game and prints its screen:
//! `cargo run --release --example play -- [--turtle] [--plain] [--folder DIR] WORDS...`
//! A word is typed and followed by Enter, except `~N` (wait N ticks), `@N` (press key code N), `=TEXT` (type without
//! Enter), `!NAME` (queue an event) and `?` (print the screen now). The screen is printed at the end too. The Lua
//! files are read from `mods/computercraft/rom` when the program is built.

use computercraft::computer::{Answer, Computer, Data, World};

/// Turtle calls are printed and answered with a `turtle_response` that says it worked.
struct Alone {
    next: f64,
}

impl World for Alone {
    fn methods(&mut self, _: usize) -> Vec<String> {
        Vec::new()
    }
    fn call(&mut self, _: &mut Computer, _: usize, _: &str, _: Vec<Data>) -> Answer {
        Ok(Vec::new())
    }
    fn turtle(&mut self, computer: &mut Computer, name: &str, args: Vec<Data>) -> Answer {
        println!("turtle.{name}{args:?}");
        Ok(match name {
            "getItemCount" | "getItemSpace" | "getFuelLevel" => vec![Data::Num(10.0)],
            _ => {
                self.next += 1.0;
                let args = vec![Data::Num(self.next), Data::Bool(true)];
                computer.queue("turtle_response", args);
                vec![Data::Num(self.next)]
            }
        })
    }
}

fn show(computer: &Computer) {
    let term = &computer.term;
    let line = "-".repeat(term.width as usize);
    println!(
        "+{line}+ cursor {},{} on={}",
        term.x + 1,
        term.y + 1,
        computer.is_on()
    );
    for y in 0..term.height {
        println!("|{}|", term.row_text(y));
    }
    println!("+{line}+");
}

fn main() {
    let mut turtle = false;
    let mut colour = true;
    let mut folder = std::env::temp_dir().join("rekkit-computer");
    let mut words = Vec::new();
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--turtle" => turtle = true,
            "--plain" => colour = false,
            "--folder" => folder = args.next().unwrap_or_default().into(),
            _ => words.push(arg),
        }
    }
    let size = if turtle { (39, 13) } else { (51, 19) };
    let mut computer = Computer::new(1, colour, turtle, size.0, size.1);
    computer.folder = Some(folder);
    computer.turn_on();
    let mut world = Alone { next: 0.0 };
    let mut run = |computer: &mut Computer, ticks: u32| {
        for _ in 0..ticks {
            computer.time += 1;
            computer.tick(&mut world, 2_000_000);
        }
    };
    run(&mut computer, 10);
    for word in words {
        let (kind, rest) = word.split_at(word.chars().next().map_or(0, char::len_utf8));
        match kind {
            "~" => run(&mut computer, rest.parse().unwrap_or(1)),
            "@" => computer.key(rest.parse().unwrap_or(0)),
            "!" => computer.queue(rest, Vec::new()),
            "?" => show(&computer),
            _ => {
                let text = if kind == "=" { rest } else { &word };
                text.chars().for_each(|c| computer.typed(c));
                if kind != "=" {
                    computer.key(28);
                }
            }
        }
        run(&mut computer, 5);
    }
    show(&computer);
}
