//! A character screen (`Terminal`). Colours are the original's indices: 15 white to 0 black.

use serde::{Deserialize, Serialize};

pub const WHITE: u8 = 15;
pub const BLACK: u8 = 0;

/// One character (a byte of the computer's text) in its colours.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cell {
    pub byte: u8,
    pub text: u8,
    pub back: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Terminal {
    pub width: i32,
    pub height: i32,
    /// From 0; may be off the screen.
    pub x: i32,
    pub y: i32,
    pub blink: bool,
    pub text: u8,
    pub back: u8,
    pub cells: Vec<Cell>,
}

impl Terminal {
    pub fn new(width: i32, height: i32) -> Self {
        let mut new = Self {
            width: width.max(1),
            height: height.max(1),
            x: 0,
            y: 0,
            blink: false,
            text: WHITE,
            back: BLACK,
            cells: Vec::new(),
        };
        new.clear();
        new
    }

    /// As a computer that starts or stops leaves it.
    pub fn reset(&mut self) {
        *self = Self::new(self.width, self.height);
    }

    fn blank(&self) -> Cell {
        Cell {
            byte: b' ',
            text: self.text,
            back: self.back,
        }
    }

    pub fn clear(&mut self) {
        self.cells = vec![self.blank(); (self.width * self.height) as usize];
    }

    pub fn row(&self, y: i32) -> &[Cell] {
        if (0..self.height).contains(&y) {
            let from = (y * self.width) as usize;
            &self.cells[from..from + self.width as usize]
        } else {
            &[]
        }
    }

    pub fn row_text(&self, y: i32) -> String {
        self.row(y).iter().map(|c| char::from(c.byte)).collect()
    }

    pub fn clear_line(&mut self) {
        if (0..self.height).contains(&self.y) {
            let blank = self.blank();
            let from = (self.y * self.width) as usize;
            self.cells[from..from + self.width as usize].fill(blank);
        }
    }

    /// Writes at the cursor, which stays; what is off the screen is lost.
    pub fn write(&mut self, bytes: &[u8]) {
        if !(0..self.height).contains(&self.y) {
            return;
        }
        for (i, &byte) in bytes.iter().enumerate() {
            let x = i64::from(self.x) + i as i64;
            if x >= i64::from(self.width) {
                break;
            }
            if x >= 0 {
                self.cells[(self.y * self.width) as usize + x as usize] = Cell {
                    byte: if byte == b'\t' { b' ' } else { byte },
                    text: self.text,
                    back: self.back,
                };
            }
        }
    }

    /// Moves the picture up by `rows` (down when negative).
    pub fn scroll(&mut self, rows: i32) {
        let old = self.clone();
        self.clear();
        for y in 0..self.height {
            if let Some(from) = y.checked_add(rows) {
                let row = old.row(from);
                let at = (y * self.width) as usize;
                self.cells[at..at + row.len()].copy_from_slice(row);
            }
        }
    }

    pub fn resize(&mut self, width: i32, height: i32) {
        if (width, height) == (self.width, self.height) {
            return;
        }
        let old = self.clone();
        (self.width, self.height) = (width.max(1), height.max(1));
        self.clear();
        for y in 0..self.height.min(old.height) {
            let n = self.width.min(old.width) as usize;
            let at = (y * self.width) as usize;
            self.cells[at..at + n].copy_from_slice(&old.row(y)[..n]);
        }
    }

    pub fn blinking(&self) -> bool {
        self.blink && (0..self.width).contains(&self.x) && (0..self.height).contains(&self.y)
    }

    /// The cells for the network: the bytes, then a byte with both colours of each.
    pub fn packed(&self) -> Vec<u8> {
        let bytes = self.cells.iter().map(|c| c.byte);
        bytes
            .chain(self.cells.iter().map(|c| c.text << 4 | c.back))
            .collect()
    }

    /// Sets the cells from `packed` ones; false if they do not fit this screen.
    pub fn unpack(&mut self, packed: &[u8]) -> bool {
        let n = (self.width * self.height) as usize;
        if packed.len() != n * 2 {
            return false;
        }
        let (bytes, colours) = packed.split_at(n);
        let cells = bytes.iter().zip(colours).map(|(&byte, &c)| Cell {
            byte,
            text: c >> 4,
            back: c & 15,
        });
        self.cells = cells.collect();
        true
    }
}

/// The original's colours by index, as RGB (`FixedWidthFontRenderer`).
pub const PALETTE: [u32; 16] = [
    0x1E_1B1B, 0xB3_312C, 0x3B_511A, 0x51_301A, 0x25_3192, 0x7B_2FBE, 0x28_7697, 0x99_9999,
    0x43_4343, 0xD8_8198, 0x41_CD34, 0xDE_DE6C, 0x66_89D3, 0xC3_54CD, 0xEB_8844, 0xF0_F0F0,
];
