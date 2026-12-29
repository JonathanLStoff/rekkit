//! Brings the mod's log lines to the game's log.
//!
//! A mod's library has a copy of the `log` crate of its own, which nobody gave a logger: every
//! line sent to it is lost. So this one keeps them, and the server writes them down.

use gravity::MOD_ID;
use mod_api::*;
use std::collections::VecDeque;
use std::sync::{Mutex, MutexGuard, PoisonError};

/// Lines kept while no server runs to write them; the oldest go first.
const MOST: usize = 500;

#[derive(Debug, Default)]
struct Lines {
    waiting: VecDeque<(ConsoleLevel, String)>,
    left_out: usize,
}

impl Lines {
    fn add(&mut self, level: ConsoleLevel, line: String) {
        if self.waiting.len() == MOST {
            self.waiting.pop_front();
            self.left_out += 1;
        }
        self.waiting.push_back((level, line));
    }
}

static LINES: Mutex<Lines> = Mutex::new(Lines {
    waiting: VecDeque::new(),
    left_out: 0,
});

fn lines() -> MutexGuard<'static, Lines> {
    LINES.lock().unwrap_or_else(PoisonError::into_inner)
}

struct Logger;

impl log::Log for Logger {
    fn enabled(&self, about: &log::Metadata<'_>) -> bool {
        about.level() <= log::Level::Info
    }

    fn log(&self, record: &log::Record<'_>) {
        if !self.enabled(record.metadata()) {
            return;
        }
        let level = match record.level() {
            log::Level::Error => ConsoleLevel::Error,
            log::Level::Warn => ConsoleLevel::Warn,
            _ => ConsoleLevel::Info,
        };
        // Written out first: the lock must not be held while something is shown as text.
        let line = record.args().to_string();
        lines().add(level, line);
    }

    fn flush(&self) {}
}

/// If the game's own logger is there after all, it stays, and nothing waits here.
pub fn register() {
    if log::set_logger(&Logger).is_ok() {
        log::set_max_level(log::LevelFilter::Info);
    }
}

/// Writes what waits to the game's log.
pub fn write_down(host: &dyn ServerHost) {
    // Its own statement: the lock must be free again before the game is asked anything.
    let Lines { waiting, left_out } = std::mem::take(&mut *lines());
    if left_out > 0 {
        let line = format!("{left_out} earlier lines are left out");
        let _ = host
            .messages()
            .console_log(MOD_ID, ConsoleLevel::Warn, &line);
    }
    for (level, line) in waiting {
        let _ = host.messages().console_log(MOD_ID, level, &line);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use log::Log;

    #[test]
    fn keeps_the_newest_lines() {
        let mut lines = Lines::default();
        for number in 0..MOST + 2 {
            lines.add(ConsoleLevel::Info, number.to_string());
        }
        assert_eq!((lines.waiting.len(), lines.left_out), (MOST, 2));
        assert_eq!(lines.waiting[0].1, "2");
    }

    #[test]
    fn warnings_wait_and_debug_lines_do_not() {
        for level in [log::Level::Warn, log::Level::Debug] {
            Logger.log(
                &log::Record::builder()
                    .level(level)
                    .args(format_args!("a line of the logging test"))
                    .build(),
            );
        }
        let kept = lines();
        let mut ours = kept
            .waiting
            .iter()
            .filter(|(_, line)| line == "a line of the logging test");
        assert!(matches!(ours.next(), Some((ConsoleLevel::Warn, _))));
        assert!(ours.next().is_none());
    }
}
