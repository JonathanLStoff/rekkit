//! The computer's screens: what each one syncs in its menu's 16-bit data slots, what a click or
//! a key press asks for, and what a press does.

use super::cpu::El02;
use super::display::{Display, COLS, ROWS};
use super::rig::Device;

/// Menu button ids. A bus id switch is `BUS` + its bit; a key typed at the terminal is `KEY` +
/// its byte.
pub const CPU_DISK: i32 = 0;
pub const CPU_CONSOLE: i32 = 8;
pub const BUS: i32 = 16;
pub const START: i32 = 24;
pub const HALT: i32 = 25;
pub const RESET: i32 = 26;
pub const KEY: i32 = 256;

/// The terminal's data slots before its characters.
pub const DISPLAY_HEAD: usize = 4;

/// Boot disk id, console id, bus id, whether it runs.
pub fn cpu_data(cpu: &El02) -> Vec<i32> {
    vec![
        i32::from(cpu.disk_id),
        i32::from(cpu.console_id),
        i32::from(cpu.bus_id),
        i32::from(cpu.running()),
    ]
}

/// The bus id and whether the bus id panel is shown; for the terminal also the cursor and the
/// characters, two a slot.
pub fn device_data(device: &Device, bus_view: bool) -> Vec<i32> {
    let mut data = vec![i32::from(device.address()), i32::from(bus_view)];
    if let Device::Display(d) = device {
        data.push(i32::from(d.curs_x) | i32::from(d.curs_y) << 8);
        data.push(i32::from(d.curs_mode));
        let pairs = d.screen.as_chunks::<2>().0;
        data.extend(pairs.iter().map(|&p| i32::from(i16::from_le_bytes(p))));
    }
    data
}

/// The characters of a terminal's saved screen (hex), two a number, as `characters` reads them.
pub fn cells(hex: &str) -> Vec<i32> {
    let digits = hex.as_bytes().as_chunks::<4>().0;
    let byte = |pair: &[u8]| {
        let text = std::str::from_utf8(pair).ok();
        text.and_then(|text| u8::from_str_radix(text, 16).ok())
            .unwrap_or(b' ')
    };
    let pair = |four: &[u8; 4]| i16::from_le_bytes([byte(&four[..2]), byte(&four[2..])]);
    digits.iter().map(|four| i32::from(pair(four))).collect()
}

/// The terminal's characters from its data slots, the cursor drawn in: a set high bit shows a
/// character inverted.
pub fn characters(data: &[i32], blink: bool) -> Vec<u8> {
    let cells = data.get(DISPLAY_HEAD..).unwrap_or_default();
    let mut out: Vec<u8> = cells
        .iter()
        .flat_map(|&v| (v as i16).to_le_bytes())
        .collect();
    out.resize(COLS * ROWS, b' ');
    let cursor = data.get(2).copied().unwrap_or(0);
    let (x, y) = ((cursor & 0xFF) as usize, (cursor >> 8 & 0xFF) as usize);
    let shown = match data.get(3) {
        Some(1) => true,
        Some(2) => blink,
        _ => false,
    };
    if shown && x < COLS && y < ROWS {
        out[y * COLS + x] ^= 0x80;
    }
    out
}

/// The switch of a row starting at `left`, 12 apart and `wide` wide, under `x`.
fn switch(x: f32, left: f32, wide: f32) -> Option<i32> {
    (0..8).find(|&n| (0.0..=wide).contains(&(x - left - 12.0 * n as f32)))
}

/// The button at `at` on the computer's screen.
pub fn cpu_click(at: [f32; 2]) -> Option<i32> {
    let [x, y] = at;
    if (57.0..=89.0).contains(&y) {
        return switch(x, 14.0, 12.0)
            .map(|n| CPU_DISK + n)
            .or_else(|| switch(x, 118.0, 12.0).map(|n| CPU_CONSOLE + n));
    }
    let bus = switch(x, 118.0, 12.0).filter(|_| (101.0..=133.0).contains(&y));
    if let Some(n) = bus {
        return Some(BUS + n);
    }
    if !(87.0..=96.0).contains(&x) {
        return None;
    }
    [(98.0, START), (111.0, HALT), (124.0, RESET)]
        .into_iter()
        .find_map(|(top, id)| (top..=top + 9.0).contains(&y).then_some(id))
}

/// The switch at `at` on the bus id panel.
pub fn bus_click(at: [f32; 2]) -> Option<i32> {
    (25.0..=41.0)
        .contains(&at[1])
        .then(|| switch(at[0], 16.0, 8.0))?
        .map(|n| BUS + n)
}

/// The terminal's byte for a key without a character, by vanilla's name for it. Shift adds 64
/// and control 32 to the cursor keys.
pub fn key_byte(key: &str, shift: bool, control: bool) -> Option<u8> {
    let extra = u8::from(shift) << 6 | u8::from(control) << 5;
    Some(match key.strip_prefix("key.keyboard.")? {
        "enter" | "keypad.enter" => 13,
        "backspace" => 8,
        "tab" => 9,
        "delete" => 127,
        "up" => 128 | extra,
        "down" => 129 | extra,
        "left" => 130 | extra,
        "right" => 131 | extra,
        "home" => 132 | extra,
        "end" => 133 | extra,
        "insert" => 134 | extra,
        // Control and a letter is that letter's control character.
        letter if control && letter.len() == 1 => match letter.as_bytes()[0] {
            c @ b'a'..=b'z' => c - b'a' + 1,
            _ => return None,
        },
        _ => return None,
    })
}

/// The terminal's byte for a typed character.
pub fn char_byte(c: char) -> Option<u8> {
    u8::try_from(c).ok().filter(|b| (1..=127).contains(b))
}

/// Does what button `id` asks of `device`. False when it is none of its buttons.
pub fn press(device: &mut Device, id: i32) -> bool {
    if let BUS..START = id {
        device.set_address(device.address() ^ 1 << (id - BUS));
        return true;
    }
    match device {
        Device::Computer(cpu) => match id {
            CPU_DISK..CPU_CONSOLE => cpu.disk_id ^= 1 << id,
            CPU_CONSOLE..BUS => cpu.console_id ^= 1 << (id - CPU_CONSOLE),
            START => cpu.warm_boot(),
            HALT => cpu.halt(),
            RESET => cpu.cold_boot(),
            _ => return false,
        },
        Device::Display(d) => match u8::try_from(id - KEY) {
            Ok(byte) => return type_key(d, byte),
            Err(_) => return false,
        },
        _ => return false,
    }
    true
}

fn type_key(display: &mut Display, byte: u8) -> bool {
    display.push_key(byte)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_computers_switches_and_buttons_work() {
        let mut device = Device::Computer(Box::default());
        let mut click = |at| {
            let id = cpu_click(at).unwrap();
            assert!(press(&mut device, id));
            match &device {
                Device::Computer(cpu) => cpu_data(cpu),
                _ => unreachable!(),
            }
        };
        assert_eq!(click([15.0, 60.0]), [3, 1, 0, 0]);
        assert_eq!(click([204.0, 60.0]), [3, 129, 0, 0]);
        assert_eq!(click([132.0, 110.0]), [3, 129, 2, 0]);
        assert_eq!(click([90.0, 100.0]), [3, 129, 2, 1]);
        assert_eq!(click([90.0, 115.0]), [3, 129, 2, 0]);
        assert_eq!(cpu_click([50.0, 100.0]), None);
        // A reset hands the ids to the boot loader.
        click([90.0, 126.0]);
        let Device::Computer(cpu) = &device else {
            unreachable!()
        };
        assert_eq!(cpu.memory[..2], [3, 129]);
    }

    #[test]
    fn the_terminal_shows_what_it_holds_and_takes_keys() {
        let mut display = Display::new();
        display.screen[81] = b'A';
        display.screen[82] = 0xC1;
        (display.curs_x, display.curs_y) = (1, 1);
        let mut device = Device::Display(Box::new(display));
        let data = device_data(&device, false);
        assert_eq!(data.len(), DISPLAY_HEAD + 2000);
        assert!(data.iter().all(|&v| i16::try_from(v).is_ok()));
        assert_eq!(characters(&data, false)[81..83], [b'A', 0xC1]);
        assert_eq!(characters(&data, true)[81], b'A' | 0x80);
        assert!(press(&mut device, KEY + 65));
        let Device::Display(d) = &mut device else {
            unreachable!()
        };
        assert_eq!(d.pop_key(), Some(65));
    }

    #[test]
    fn keys_and_bus_switches() {
        assert_eq!(key_byte("key.keyboard.up", true, false), Some(192));
        assert_eq!(key_byte("key.keyboard.enter", false, false), Some(13));
        assert_eq!(key_byte("key.keyboard.c", false, true), Some(3));
        assert_eq!(key_byte("key.keyboard.c", false, false), None);
        assert_eq!(char_byte('é'), None);
        assert_eq!(bus_click([30.0, 30.0]), Some(BUS + 1));
        assert_eq!(bus_click([26.0, 30.0]), None);
        assert_eq!(bus_click([30.0, 50.0]), None);
    }
}
