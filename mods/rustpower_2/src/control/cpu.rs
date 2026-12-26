//! The computer's processor (`TileCPU`): a 65EL02, a 65C02 with 16-bit modes, a second (return)
//! stack in `r`, Forth's threaded-code pointer in `i`, a multiply/divide accumulator half in `d`,
//! and an MMU instruction that maps a Redbus device into a 256-byte window of memory.
//!
//! The original's own quirks are kept, because the Forth system disks were built against them:
//! `BIT`/`TRB`/`TSB` set Z when the masked value is not zero, and `TRB`/`TSB` change A, not memory.

use std::collections::HashMap;

/// Onboard memory, at address 0. The seven banks above it are the backplane's.
pub const ONBOARD: usize = 8192;
/// Where a cold boot puts the boot loader and starts.
pub const BOOT_ADDR: u16 = 0x0400;
/// Instructions a running computer gains each tick, and the most it may save up.
pub const SLICE: i32 = 1_000;
pub const MAX_SLICE: i32 = 100_000;
/// The original's boot loader.
pub static BOOT_ROM: &[u8] = include_bytes!("rpcboot.bin");

/// What the processor reaches outside its own onboard memory.
pub trait Bus {
    /// A byte of backplane bank `bank` (0..=6); 255 where there is no memory.
    fn bank_read(&mut self, bank: usize, offset: usize) -> u8;
    fn bank_write(&mut self, bank: usize, offset: usize, value: u8);
    /// A register of the Redbus device at `addr`; None when nothing answers.
    fn redbus_read(&mut self, addr: u8, reg: u8) -> Option<u8>;
    /// False when nothing answers.
    fn redbus_write(&mut self, addr: u8, reg: u8, value: u8) -> bool;
}

/// A bus with nothing on it.
pub struct NoBus;

impl Bus for NoBus {
    fn bank_read(&mut self, _: usize, _: usize) -> u8 {
        255
    }
    fn bank_write(&mut self, _: usize, _: usize, _: u8) {}
    fn redbus_read(&mut self, _: u8, _: u8) -> Option<u8> {
        None
    }
    fn redbus_write(&mut self, _: u8, _: u8, _: u8) -> bool {
        false
    }
}

/// The processor status bits, plus the emulation flag beside them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Flags {
    pub c: bool,
    pub z: bool,
    pub i: bool,
    pub d: bool,
    /// 8-bit index registers.
    pub x: bool,
    /// 8-bit accumulator and memory.
    pub m: bool,
    pub v: bool,
    pub n: bool,
    /// Emulation mode: the stack stays in one page.
    pub e: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct El02 {
    pub memory: Vec<u8>,
    pub a: u16,
    /// The accumulator's high half while it is 8 bits wide.
    pub b: u16,
    pub x: u16,
    pub y: u16,
    pub d: u16,
    pub i: u16,
    pub sp: u16,
    pub r: u16,
    pub pc: u16,
    pub flags: Flags,
    /// Where a warm boot and `BRK` go.
    pub por: u16,
    pub brk: u16,
    /// The Redbus device mapped in, the window's base, and whether it is open.
    pub mmu_device: u8,
    pub mmu_window: u16,
    pub mmu_open: bool,
    /// The part of this memory other computers see through the Redbus.
    pub mmu_shared: u16,
    pub mmu_share: bool,
    /// Instructions in hand; negative while halted.
    pub cycles: i32,
    pub rtc: u32,
    /// The bus ids of the boot disk drive and console, and this computer's own.
    pub disk_id: u8,
    pub console_id: u8,
    pub bus_id: u8,
    /// Set by `STP`: the original's joke, which sets the space above alight.
    pub on_fire: bool,
    waiting: bool,
    timed_out: bool,
    device_used: bool,
}

impl Default for El02 {
    fn default() -> Self {
        let mut cpu = Self {
            memory: vec![0; ONBOARD],
            a: 0,
            b: 0,
            x: 0,
            y: 0,
            d: 0,
            i: 0,
            sp: 0,
            r: 0,
            pc: 0,
            flags: Flags::default(),
            por: 0,
            brk: 0,
            mmu_device: 0,
            mmu_window: 0,
            mmu_open: false,
            mmu_shared: 0,
            mmu_share: false,
            cycles: -1,
            rtc: 0,
            disk_id: 2,
            console_id: 1,
            bus_id: 0,
            on_fire: false,
            waiting: false,
            timed_out: false,
            device_used: false,
        };
        cpu.cold_boot();
        cpu
    }
}

fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write;
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        let _ = write!(out, "{b:02x}");
    }
    out
}

fn unhex(text: &str) -> Option<Vec<u8>> {
    let (pairs, []) = text.as_bytes().as_chunks::<2>() else {
        return None;
    };
    let digit = |c: u8| (c as char).to_digit(16).map(|d| d as u8);
    pairs
        .iter()
        .map(|&[high, low]| Some(digit(high)? << 4 | digit(low)?))
        .collect()
}

impl El02 {
    /// Resets the registers, reloads the boot loader and halts. The rest of memory stays.
    pub fn cold_boot(&mut self) {
        self.por = 0x2000;
        self.brk = 0x2000;
        self.sp = 0x0200;
        self.r = 0x0300;
        self.pc = BOOT_ADDR;
        self.a = 0;
        self.x = 0;
        self.y = 0;
        self.d = 0;
        self.flags = Flags {
            e: true,
            m: true,
            x: true,
            ..Flags::default()
        };
        self.memory[0] = self.disk_id;
        self.memory[1] = self.console_id;
        let at = BOOT_ADDR as usize;
        self.memory[at..at + BOOT_ROM.len()].copy_from_slice(BOOT_ROM);
        self.cycles = -1;
    }

    /// Starts a halted computer where it stopped; restarts a running one at its reset address.
    pub fn warm_boot(&mut self) {
        if self.running() {
            self.sp = 0x0200;
            self.r = 0x0300;
            self.pc = self.por;
        }
        self.cycles = 0;
    }

    pub fn halt(&mut self) {
        self.cycles = -1;
    }

    pub fn running(&self) -> bool {
        self.cycles >= 0
    }

    /// One world tick: runs until the instructions in hand are spent, `WAI`, or a Redbus timeout.
    pub fn tick(&mut self, bus: &mut dyn Bus) {
        self.rtc = self.rtc.wrapping_add(1);
        if !self.running() {
            return;
        }
        self.timed_out = false;
        self.device_used = false;
        self.waiting = false;
        self.cycles = (self.cycles + SLICE).min(MAX_SLICE);
        while self.cycles > 0 && !self.waiting && !self.timed_out {
            self.cycles -= 1;
            self.step(bus);
        }
    }

    /// Another computer reading this one through the Redbus: its shared window, if open. Only
    /// onboard memory is reached.
    pub fn shared_read(&self, reg: u8) -> u8 {
        if !self.mmu_share {
            return 0;
        }
        let at = self.mmu_shared.wrapping_add(u16::from(reg)) as usize;
        self.memory.get(at).copied().unwrap_or(255)
    }

    pub fn shared_write(&mut self, reg: u8, value: u8) {
        let at = self.mmu_shared.wrapping_add(u16::from(reg)) as usize;
        if let (true, Some(cell)) = (self.mmu_share, self.memory.get_mut(at)) {
            *cell = value;
        }
    }

    pub fn status(&self) -> u8 {
        let f = &self.flags;
        [f.c, f.z, f.i, f.d, f.x, f.m, f.v, f.n]
            .iter()
            .enumerate()
            .fold(0, |bits, (n, &on)| bits | u8::from(on) << n)
    }

    fn set_status(&mut self, bits: u8) {
        let bit = |n: u8| bits >> n & 1 == 1;
        self.flags.c = bit(0);
        self.flags.z = bit(1);
        self.flags.i = bit(2);
        self.flags.d = bit(3);
        self.flags.v = bit(6);
        self.flags.n = bit(7);
        if self.flags.e {
            self.flags.x = false;
            self.flags.m = false;
            return;
        }
        self.flags.x = bit(4);
        if self.flags.x {
            self.x &= 0xFF;
            self.y &= 0xFF;
        }
        if bit(5) != self.flags.m {
            if bit(5) {
                self.split_a();
            } else {
                self.a |= self.b << 8;
            }
            self.flags.m = bit(5);
        }
    }

    /// Moves the accumulator's high half to B.
    fn split_a(&mut self) {
        self.b = self.a >> 8;
        self.a &= 0xFF;
    }

    // ---- memory ----

    /// The window's register for `addr`, when the open MMU window covers it.
    fn window(&self, addr: u32) -> Option<u8> {
        let base = u32::from(self.mmu_window);
        (self.mmu_open && (base..base + 256).contains(&addr)).then(|| (addr - base) as u8)
    }

    /// Addresses past 0xFFFF wrap, but only below the Redbus window, as in the original.
    fn read(&mut self, bus: &mut dyn Bus, addr: u32) -> u8 {
        if let Some(reg) = self.window(addr) {
            return match bus.redbus_read(self.mmu_device, reg) {
                Some(value) => {
                    self.device_used = true;
                    value
                }
                None => {
                    self.timed_out = true;
                    0
                }
            };
        }
        let addr = addr as usize & 0xFFFF;
        match self.memory.get(addr) {
            Some(&value) => value,
            None => bus.bank_read(addr / ONBOARD - 1, addr % ONBOARD),
        }
    }

    fn write(&mut self, bus: &mut dyn Bus, addr: u32, value: u8) {
        if let Some(reg) = self.window(addr) {
            if bus.redbus_write(self.mmu_device, reg, value) {
                self.device_used = true;
            } else {
                self.timed_out = true;
            }
            return;
        }
        let addr = addr as usize & 0xFFFF;
        match self.memory.get_mut(addr) {
            Some(cell) => *cell = value,
            None => bus.bank_write(addr / ONBOARD - 1, addr % ONBOARD, value),
        }
    }

    fn read_word(&mut self, bus: &mut dyn Bus, addr: u32) -> u16 {
        let low = self.read(bus, addr);
        u16::from_le_bytes([low, self.read(bus, addr + 1)])
    }

    /// A value of the width `byte` says.
    fn get(&mut self, bus: &mut dyn Bus, addr: u32, byte: bool) -> u16 {
        if byte {
            u16::from(self.read(bus, addr))
        } else {
            self.read_word(bus, addr)
        }
    }

    fn put(&mut self, bus: &mut dyn Bus, addr: u32, value: u16, byte: bool) {
        self.write(bus, addr, value as u8);
        if !byte {
            self.write(bus, addr + 1, (value >> 8) as u8);
        }
    }

    fn fetch(&mut self, bus: &mut dyn Bus) -> u16 {
        let value = self.read(bus, u32::from(self.pc));
        self.pc = self.pc.wrapping_add(1);
        u16::from(value)
    }

    fn fetch_word(&mut self, bus: &mut dyn Bus) -> u16 {
        let low = self.fetch(bus);
        low | self.fetch(bus) << 8
    }

    fn immediate(&mut self, bus: &mut dyn Bus, byte: bool) -> u16 {
        if byte {
            self.fetch(bus)
        } else {
            self.fetch_word(bus)
        }
    }

    // ---- operand addresses ----

    /// Zero page plus an index register; an 8-bit index wraps within the page.
    fn zero_page_indexed(&mut self, bus: &mut dyn Bus, index: u16) -> u32 {
        let addr = u32::from(self.fetch(bus)) + u32::from(index);
        if self.flags.x {
            addr & 0xFF
        } else {
            addr
        }
    }

    fn absolute_indexed(&mut self, bus: &mut dyn Bus, index: u16) -> u32 {
        u32::from(self.fetch_word(bus).wrapping_add(index))
    }

    /// The address opcodes of the form `aaabbbbb` use for the eight accumulator operations.
    fn operand(&mut self, bus: &mut dyn Bus, mode: u8) -> u32 {
        let y = self.y;
        let addr = match mode {
            0x01 => {
                let pointer = self.fetch(bus).wrapping_add(self.x) & 0xFF;
                self.read_word(bus, u32::from(pointer))
            }
            0x03 => self.fetch(bus).wrapping_add(self.sp),
            0x05 => self.fetch(bus),
            0x07 => self.fetch(bus).wrapping_add(self.r),
            0x0D => self.fetch_word(bus),
            0x11 | 0x12 => {
                let pointer = self.fetch(bus);
                let base = self.read_word(bus, u32::from(pointer));
                base.wrapping_add(if mode == 0x11 { y } else { 0 })
            }
            0x13 | 0x17 => {
                let stack = if mode == 0x13 { self.sp } else { self.r };
                let pointer = self.fetch(bus).wrapping_add(stack);
                self.read_word(bus, u32::from(pointer)).wrapping_add(y)
            }
            0x15 => return self.zero_page_indexed(bus, self.x),
            0x19 => return self.absolute_indexed(bus, y),
            _ => return self.absolute_indexed(bus, self.x),
        };
        u32::from(addr)
    }

    /// The address for the four modes shared by shifts, `INC`/`DEC` and `MUL`/`DIV`.
    fn plain_operand(&mut self, bus: &mut dyn Bus, column: u8) -> u32 {
        match column {
            0 => u32::from(self.fetch(bus)),
            1 => u32::from(self.fetch_word(bus)),
            2 => self.zero_page_indexed(bus, self.x),
            _ => self.absolute_indexed(bus, self.x),
        }
    }

    // ---- stacks ----

    fn push(&mut self, bus: &mut dyn Bus, value: u16, byte: bool) {
        if !byte {
            self.push(bus, value >> 8, true);
        }
        let next = self.sp.wrapping_sub(1);
        self.sp = if self.flags.e {
            self.sp & 0xFF00 | next & 0xFF
        } else {
            next
        };
        self.write(bus, u32::from(self.sp), value as u8);
    }

    fn pop(&mut self, bus: &mut dyn Bus, byte: bool) -> u16 {
        let low = u16::from(self.read(bus, u32::from(self.sp)));
        let next = self.sp.wrapping_add(1);
        self.sp = if self.flags.e {
            self.sp & 0xFF00 | next & 0xFF
        } else {
            next
        };
        if byte {
            low
        } else {
            low | self.pop(bus, true) << 8
        }
    }

    /// Push onto the return stack.
    fn push_r(&mut self, bus: &mut dyn Bus, value: u16, byte: bool) {
        if !byte {
            self.push_r(bus, value >> 8, true);
        }
        self.r = self.r.wrapping_sub(1);
        self.write(bus, u32::from(self.r), value as u8);
    }

    fn pop_r(&mut self, bus: &mut dyn Bus, byte: bool) -> u16 {
        let low = u16::from(self.read(bus, u32::from(self.r)));
        self.r = self.r.wrapping_add(1);
        if byte {
            low
        } else {
            low | self.pop_r(bus, true) << 8
        }
    }

    // ---- arithmetic ----

    fn sign(byte: bool) -> u16 {
        if byte {
            0x80
        } else {
            0x8000
        }
    }

    fn mask(byte: bool) -> u16 {
        if byte {
            0xFF
        } else {
            0xFFFF
        }
    }

    /// N and Z from a value as wide as the accumulator.
    fn nz(&mut self, value: u16) {
        self.flags.n = value & Self::sign(self.flags.m) != 0;
        self.flags.z = value == 0;
    }

    /// N and Z from a value as wide as the index registers.
    fn nz_index(&mut self, value: u16) {
        self.flags.n = value & Self::sign(self.flags.x) != 0;
        self.flags.z = value == 0;
    }

    fn set_a(&mut self, value: u16) {
        self.a = value;
        self.nz(value);
    }

    fn narrow_m(&self, value: u16) -> u16 {
        value & Self::mask(self.flags.m)
    }

    fn narrow_x(&self, value: u16) -> u16 {
        value & Self::mask(self.flags.x)
    }

    fn add(&mut self, value: u16) {
        let (a, v) = (i32::from(self.a), i32::from(value));
        let carry = i32::from(self.flags.c);
        if self.flags.m && self.flags.d {
            let mut low = (a & 15) + (v & 15) + carry;
            if low > 9 {
                low = ((low + 6) & 15) + 16;
            }
            let mut sum = (a & 0xF0) + (v & 0xF0) + low;
            if sum > 160 {
                sum += 96;
            }
            self.flags.c = sum > 100;
            self.flags.v = false;
            self.set_a((sum & 0xFF) as u16);
            return;
        }
        let sum = a + v + carry;
        let sign = i32::from(Self::sign(self.flags.m));
        self.flags.c = sum > i32::from(Self::mask(self.flags.m));
        self.flags.v = (sum ^ a) & (sum ^ v) & sign != 0;
        self.set_a(self.narrow_m(sum as u16));
    }

    fn subtract(&mut self, value: u16) {
        let (a, v) = (i32::from(self.a), i32::from(value));
        let borrow = 1 - i32::from(self.flags.c);
        if self.flags.m && self.flags.d {
            let mut low = (a & 15) - (v & 15) - borrow;
            if low < 0 {
                low = ((low - 6) & 15) - 16;
            }
            let mut left = (a & 0xF0) - (v & 0xF0) + low;
            if left < 0 {
                left -= 96;
            }
            self.flags.c = left < 100;
            self.flags.v = false;
            self.set_a((left & 0xFF) as u16);
            return;
        }
        let left = a - v - borrow;
        let sign = i32::from(Self::sign(self.flags.m));
        self.flags.c = left & (sign << 1) == 0;
        self.flags.v = (left ^ a) & (left ^ -v) & sign != 0;
        self.set_a(self.narrow_m(left as u16));
    }

    /// D:A = A * value; signed while carry is set.
    fn multiply(&mut self, value: u16) {
        let (a, bits) = (self.a, if self.flags.m { 8 } else { 16 });
        let product: i32 = match (self.flags.m, self.flags.c) {
            (true, true) => i32::from(value as i8) * i32::from(a as i8),
            (false, true) => i32::from(value as i16) * i32::from(a as i16),
            (_, false) => i32::from(value).wrapping_mul(i32::from(a)),
        };
        self.a = self.narrow_m(product as u16);
        self.d = self.narrow_m((product >> bits) as u16);
        self.flags.n = product < 0;
        self.flags.z = product == 0;
        self.flags.v = self.d != 0 && self.d != Self::mask(self.flags.m);
    }

    /// A = D:A / value, D = the remainder; signed while carry is set.
    fn divide(&mut self, value: u16) {
        if value == 0 {
            self.a = 0;
            self.d = 0;
            self.flags.v = true;
            self.flags.z = false;
            self.flags.n = false;
            return;
        }
        let low = i64::from(self.a);
        let (dividend, divisor) = match (self.flags.m, self.flags.c) {
            (true, true) => (i64::from(self.d as i8) << 8 | low, i64::from(value as i8)),
            (true, false) => (i64::from(self.d) << 8 | low, i64::from(value)),
            (false, true) => (
                i64::from(self.d as i16) << 16 | low,
                i64::from(value as i16),
            ),
            // The original shifts a 32-bit integer, so a dividend from 2^31 up is negative.
            (false, false) => (
                i64::from((u32::from(self.d) << 16 | u32::from(self.a)) as i32),
                i64::from(value),
            ),
        };
        let quotient = dividend / divisor;
        self.d = self.narrow_m((dividend % divisor) as u16);
        self.a = self.narrow_m(quotient as u16);
        self.flags.v = match (self.flags.m, self.flags.c) {
            (true, false) => quotient > 0xFF,
            (true, true) => i8::try_from(quotient).is_err(),
            (false, true) => i16::try_from(quotient).is_err(),
            (false, false) => quotient > 0xFFFF,
        };
        self.flags.z = self.a == 0;
        self.flags.n = quotient < 0;
    }

    fn compare(&mut self, register: u16, value: u16, byte: bool) {
        let left = i32::from(register) - i32::from(value);
        self.flags.c = left >= 0;
        self.flags.z = left == 0;
        self.flags.n = left & i32::from(Self::sign(byte)) != 0;
    }

    /// Shifts and rotates: 0 ASL, 1 ROL, 2 LSR, 3 ROR.
    fn shift(&mut self, kind: u8, value: u16) -> u16 {
        let sign = Self::sign(self.flags.m);
        let carry = self.flags.c;
        let out = if kind < 2 {
            self.flags.c = value & sign != 0;
            self.narrow_m(value << 1 | u16::from(kind == 1 && carry))
        } else {
            self.flags.c = value & 1 != 0;
            value >> 1 | if kind == 3 && carry { sign } else { 0 }
        };
        self.nz(out);
        out
    }

    fn test_bits(&mut self, value: u16) {
        let sign = Self::sign(self.flags.m);
        self.flags.n = value & sign != 0;
        self.flags.v = value & sign >> 1 != 0;
        self.flags.z = value & self.a != 0;
    }

    fn branch(&mut self, bus: &mut dyn Bus, taken: bool) {
        let by = self.fetch(bus) as u8 as i8;
        if taken {
            self.pc = self.pc.wrapping_add_signed(i16::from(by));
        }
    }

    /// A 16-bit value into the accumulator; B takes the high half when it is 8 bits wide.
    fn set_wide(&mut self, value: u16) {
        self.a = value;
        if self.flags.m {
            self.split_a();
        }
    }

    fn mmu(&mut self, action: u16) {
        match action {
            0x00 => {
                let device = self.a as u8;
                if self.mmu_device != device {
                    // Only one device answers in a slice.
                    self.timed_out |= self.device_used;
                    self.mmu_device = device;
                }
            }
            0x01 => self.mmu_window = self.a,
            0x02 => self.mmu_open = true,
            0x03 => self.mmu_shared = self.a,
            0x04 => self.mmu_share = true,
            0x05 => self.brk = self.a,
            0x06 => self.por = self.a,
            0x80 => self.a = u16::from(self.mmu_device),
            0x81 => self.set_wide(self.mmu_window),
            0x82 => self.mmu_open = false,
            0x83 => self.set_wide(self.mmu_shared),
            0x84 => self.mmu_share = false,
            0x85 => self.set_wide(self.brk),
            0x86 => self.set_wide(self.por),
            0x87 => {
                self.a = self.rtc as u16;
                self.d = (self.rtc >> 16) as u16;
            }
            _ => {}
        }
    }

    /// The eight accumulator operations, by the opcode's top three bits.
    fn accumulate(&mut self, bus: &mut dyn Bus, op: u8) {
        let (operation, mode) = (op >> 5, op & 0x1F);
        let byte = self.flags.m;
        if operation == 4 {
            let addr = self.operand(bus, mode);
            return self.put(bus, addr, self.a, byte);
        }
        let value = if mode == 0x09 {
            self.immediate(bus, byte)
        } else {
            let addr = self.operand(bus, mode);
            self.get(bus, addr, byte)
        };
        match operation {
            0 => self.set_a(self.a | value),
            1 => self.set_a(self.a & value),
            2 => self.set_a(self.a ^ value),
            3 => self.add(value),
            5 => self.set_a(value),
            6 => self.compare(self.a, value, byte),
            _ => self.subtract(value),
        }
    }

    /// Runs one instruction.
    pub fn step(&mut self, bus: &mut dyn Bus) {
        let op = self.fetch(bus) as u8;
        let (m, x) = (self.flags.m, self.flags.x);
        match op {
            // BIT #: only Z, and the right way round.
            0x89 => {
                let value = self.immediate(bus, m);
                self.flags.z = value & self.a == 0;
            }
            _ if matches!(op & 0x0F, 1 | 3 | 5 | 7 | 9 | 0xD) || op & 0x1F == 0x12 => {
                self.accumulate(bus, op);
            }
            // Shifts, DEC and INC on memory.
            _ if matches!(op & 0x0F, 6 | 0xE) && !(0x80..0xC0).contains(&op) => {
                let column = op >> 3 & 1 | op >> 3 & 2;
                let addr = self.plain_operand(bus, column);
                let value = self.get(bus, addr, m);
                let out = match op >> 5 {
                    6 | 7 => {
                        let by = if op >> 5 == 6 { u16::MAX } else { 1 };
                        let out = self.narrow_m(value.wrapping_add(by));
                        self.nz(out);
                        out
                    }
                    kind => self.shift(kind, value),
                };
                self.put(bus, addr, out, m);
            }
            // MUL and DIV.
            0x0F | 0x1F | 0x2F | 0x3F | 0x4F | 0x5F | 0x6F | 0x7F => {
                let column = [0, 2, 1, 3][usize::from(op >> 4 & 3)];
                let addr = self.plain_operand(bus, column);
                let value = self.get(bus, addr, m);
                if op < 0x40 {
                    self.multiply(value);
                } else {
                    self.divide(value);
                }
            }
            0x0A | 0x2A | 0x4A | 0x6A => self.a = self.shift(op >> 5, self.a),
            // Branches.
            0x10 => self.branch(bus, !self.flags.n),
            0x30 => self.branch(bus, self.flags.n),
            0x50 => self.branch(bus, !self.flags.v),
            0x70 => self.branch(bus, self.flags.v),
            0x80 => self.branch(bus, true),
            0x90 => self.branch(bus, !self.flags.c),
            0xB0 => self.branch(bus, self.flags.c),
            0xD0 => self.branch(bus, !self.flags.z),
            0xF0 => self.branch(bus, self.flags.z),
            // Jumps, calls and returns.
            0x00 => {
                self.push(bus, self.pc, false);
                self.push(bus, u16::from(self.status()), true);
                self.pc = self.brk;
            }
            0x20 | 0xFC => {
                self.push(bus, self.pc.wrapping_add(1), false);
                self.pc = if op == 0x20 {
                    self.fetch_word(bus)
                } else {
                    let at = self.absolute_indexed(bus, self.x);
                    self.read_word(bus, at)
                };
            }
            0x40 => {
                let status = self.pop(bus, true);
                self.set_status(status as u8);
                self.pc = self.pop(bus, false);
            }
            0x4C => self.pc = self.fetch_word(bus),
            0x60 => self.pc = self.pop(bus, false).wrapping_add(1),
            0x6C => {
                let at = self.fetch_word(bus);
                self.pc = self.read_word(bus, u32::from(at));
            }
            0x7C => {
                let at = self.absolute_indexed(bus, self.x);
                self.pc = self.read_word(bus, at);
            }
            // Threaded code: NXT, ENT, NXA.
            0x02 => {
                self.pc = self.read_word(bus, u32::from(self.i));
                self.i = self.i.wrapping_add(2);
            }
            0x22 => {
                self.push_r(bus, self.i, false);
                self.i = self.pc.wrapping_add(2);
                self.pc = self.read_word(bus, u32::from(self.pc));
            }
            0x42 => {
                self.a = self.get(bus, u32::from(self.i), m);
                self.i = self.i.wrapping_add(if m { 1 } else { 2 });
            }
            // Bit tests.
            0x24 | 0x2C | 0x34 | 0x3C => {
                let column = op >> 3 & 1 | op >> 3 & 2;
                let addr = self.plain_operand(bus, column);
                let value = self.get(bus, addr, m);
                self.test_bits(value);
            }
            0x04 | 0x0C | 0x14 | 0x1C => {
                let addr = if op & 8 == 0 {
                    self.fetch(bus)
                } else {
                    self.fetch_word(bus)
                };
                let value = self.get(bus, u32::from(addr), m);
                self.flags.z = value & self.a != 0;
                if op & 0x10 == 0 {
                    self.a |= value;
                } else {
                    self.a &= !value;
                }
            }
            // Stores of zero, X and Y.
            0x64 | 0x74 | 0x9C | 0x9E => {
                let column = match op {
                    0x64 => 0,
                    0x9C => 1,
                    0x74 => 2,
                    _ => 3,
                };
                let addr = self.plain_operand(bus, column);
                self.put(bus, addr, 0, m);
            }
            0x84 | 0x8C | 0x94 => {
                let addr = self.plain_operand(bus, op >> 3 & 1 | op >> 3 & 2);
                self.put(bus, addr, self.y, x);
            }
            0x86 | 0x8E | 0x96 => {
                let addr = match op {
                    0x96 => self.zero_page_indexed(bus, self.y),
                    _ => self.plain_operand(bus, op >> 3 & 1),
                };
                self.put(bus, addr, self.x, x);
            }
            // Loads of X and Y. N follows the accumulator's width, as the original has it.
            0xA0 | 0xA4 | 0xAC | 0xB4 | 0xBC => {
                self.y = if op == 0xA0 {
                    self.immediate(bus, x)
                } else {
                    let addr = self.plain_operand(bus, op >> 3 & 1 | op >> 3 & 2);
                    self.get(bus, addr, x)
                };
                self.nz(self.y);
            }
            0xA2 | 0xA6 | 0xAE | 0xB6 | 0xBE => {
                self.x = if op == 0xA2 {
                    self.immediate(bus, x)
                } else {
                    let addr = match op {
                        0xB6 => self.zero_page_indexed(bus, self.y),
                        0xBE => self.absolute_indexed(bus, self.y),
                        _ => self.plain_operand(bus, op >> 3 & 1),
                    };
                    self.get(bus, addr, x)
                };
                self.nz(self.x);
            }
            0xC0 | 0xC4 | 0xCC | 0xE0 | 0xE4 | 0xEC => {
                let register = if op < 0xE0 { self.y } else { self.x };
                let value = if op & 0x0F == 0 {
                    self.immediate(bus, x)
                } else {
                    let addr = self.plain_operand(bus, op >> 3 & 1);
                    self.get(bus, addr, x)
                };
                self.compare(register, value, x);
            }
            // Register increments.
            0x1A => self.set_a(self.narrow_m(self.a.wrapping_add(1))),
            0x3A => self.set_a(self.narrow_m(self.a.wrapping_sub(1))),
            0x88 | 0xC8 => {
                let by = if op == 0xC8 { 1 } else { u16::MAX };
                self.y = self.narrow_x(self.y.wrapping_add(by));
                self.nz(self.y);
            }
            0xCA | 0xE8 => {
                let by = if op == 0xE8 { 1 } else { u16::MAX };
                self.x = self.narrow_x(self.x.wrapping_add(by));
                self.nz(self.x);
            }
            // The stack.
            0x08 => self.push(bus, u16::from(self.status()), true),
            0x28 => {
                let status = self.pop(bus, true);
                self.set_status(status as u8);
            }
            0x48 => self.push(bus, self.a, m),
            0x5A => self.push(bus, self.y, x),
            0xDA => self.push(bus, self.x, x),
            0xDF => self.push(bus, self.d, m),
            0x68 => {
                let value = self.pop(bus, m);
                self.set_a(value);
            }
            0x7A => {
                self.y = self.pop(bus, x);
                self.nz_index(self.y);
            }
            0xFA => {
                self.x = self.pop(bus, x);
                self.nz_index(self.x);
            }
            0xCF => self.d = self.pop(bus, m),
            0x62 => {
                let by = self.fetch(bus);
                self.push(bus, self.pc.wrapping_add(by), false);
            }
            0xD4 | 0x54 => {
                let pointer = self.fetch(bus);
                let value = self.read_word(bus, u32::from(pointer));
                if op == 0xD4 {
                    self.push(bus, value, false);
                } else {
                    self.push_r(bus, value, false);
                }
            }
            0xF4 => {
                let value = self.fetch_word(bus);
                self.push(bus, value, false);
            }
            // The return stack.
            0x0B => self.push_r(bus, self.i, false),
            0x1B => self.push_r(bus, self.x, x),
            0x4B => self.push_r(bus, self.a, m),
            0x5B => self.push_r(bus, self.y, x),
            0x44 => {
                let value = self.fetch_word(bus);
                self.push_r(bus, value, false);
            }
            0x82 => {
                let by = self.fetch(bus);
                self.push_r(bus, self.pc.wrapping_add(by), false);
            }
            0x2B => {
                self.i = self.pop_r(bus, false);
                self.nz_index(self.i);
            }
            0x3B => {
                self.x = self.pop_r(bus, x);
                self.nz_index(self.x);
            }
            0x6B => {
                let value = self.pop_r(bus, m);
                self.set_a(value);
            }
            0x7B => {
                self.y = self.pop_r(bus, x);
                self.nz_index(self.y);
            }
            // Transfers.
            0x5C => {
                self.i = self.x;
                self.nz_index(self.x);
            }
            0x8A => self.set_a(self.narrow_m(self.x)),
            0x8B => {
                if x {
                    self.sp = self.r & 0xFF00 | self.x & 0xFF;
                } else {
                    self.r = self.x;
                }
                self.nz_index(self.r);
            }
            0x98 => {
                self.a = self.narrow_m(self.y);
                self.nz_index(self.y);
            }
            0x9A => {
                self.sp = if x {
                    self.sp & 0xFF00 | self.x & 0xFF
                } else {
                    self.x
                };
                self.nz_index(self.x);
            }
            0x9B => {
                self.y = self.x;
                self.nz_index(self.y);
            }
            0xA8 => {
                self.y = self.narrow_x(self.a);
                self.nz_index(self.y);
            }
            0xAA | 0xAB | 0xBA | 0xBB | 0xDC => {
                let from = match op {
                    0xAA => self.a,
                    0xAB => self.r,
                    0xBA => self.sp,
                    0xBB => self.y,
                    _ => self.i,
                };
                self.x = self.narrow_x(from);
                self.nz_index(self.x);
            }
            0xAF => self.set_a(self.narrow_m(self.d)),
            0xBF => {
                self.d = if m { self.a | self.b << 8 } else { self.a };
                self.nz(self.a);
            }
            0x8F => {
                self.d = 0;
                self.b = 0;
            }
            0x9F => {
                self.d = if self.a & Self::sign(m) != 0 {
                    0xFFFF
                } else {
                    0
                };
                self.b = self.d & 0xFF;
            }
            0xEB => {
                if m {
                    std::mem::swap(&mut self.a, &mut self.b);
                } else {
                    self.a = self.a.swap_bytes();
                }
            }
            // Flags and modes.
            0x18 => self.flags.c = false,
            0x38 => self.flags.c = true,
            0x58 => self.flags.i = false,
            0x78 => self.flags.i = true,
            0xB8 => self.flags.v = false,
            0xD8 => self.flags.d = false,
            0xF8 => self.flags.d = true,
            0xC2 => {
                let bits = self.fetch(bus) as u8;
                self.set_status(self.status() & !bits);
            }
            0xE2 => {
                let bits = self.fetch(bus) as u8;
                self.set_status(self.status() | bits);
            }
            0xFB if self.flags.e != self.flags.c => {
                std::mem::swap(&mut self.flags.e, &mut self.flags.c);
                if self.flags.e {
                    if !m {
                        self.b = self.a >> 8;
                    }
                    self.flags.m = true;
                    self.flags.x = true;
                    self.a &= 0xFF;
                    self.x &= 0xFF;
                    self.y &= 0xFF;
                }
            }
            // The machine.
            0xCB => self.waiting = true,
            0xDB => {
                self.cycles = -1;
                self.on_fire = true;
            }
            0xEF => {
                let action = self.fetch(bus);
                self.mmu(action);
            }
            _ => {}
        }
    }

    // ---- saving ----

    /// Forgets what only matters while a tick runs, or is meaningless in this mode.
    pub fn settle(&mut self) {
        self.waiting = false;
        self.timed_out = false;
        self.device_used = false;
        self.on_fire = false;
        if !self.flags.m {
            self.b = 0;
        }
    }

    pub fn save(&self, nbt: &mut HashMap<String, String>) {
        let f = &self.flags;
        let modes = [f.e, self.mmu_open, self.mmu_share, f.m, f.x]
            .iter()
            .enumerate()
            .fold(0u8, |bits, (n, &on)| bits | u8::from(on) << n);
        let accumulator = if f.m {
            self.a & 0xFF | self.b << 8
        } else {
            self.a
        };
        for (key, value) in [
            ("por", i64::from(self.por)),
            ("brk", i64::from(self.brk)),
            ("efl", i64::from(modes)),
            ("fl", i64::from(self.status())),
            ("rsp", i64::from(self.sp)),
            ("rpc", i64::from(self.pc)),
            ("ra", i64::from(accumulator)),
            ("rx", i64::from(self.x)),
            ("ry", i64::from(self.y)),
            ("rd", i64::from(self.d)),
            ("rr", i64::from(self.r)),
            ("ri", i64::from(self.i)),
            ("mmrb", i64::from(self.mmu_window)),
            ("mmrbw", i64::from(self.mmu_shared)),
            ("mmra", i64::from(self.mmu_device)),
            ("cyc", i64::from(self.cycles)),
            ("rtct", i64::from(self.rtc)),
            ("b0", i64::from(self.disk_id)),
            ("b1", i64::from(self.console_id)),
            ("rbaddr", i64::from(self.bus_id)),
        ] {
            nbt.insert(key.into(), value.to_string());
        }
        nbt.insert("ram".into(), hex(&self.memory));
    }

    /// The saved computer; one just placed when there is no memory in `nbt`.
    pub fn load(nbt: &HashMap<String, String>) -> Self {
        let mut cpu = Self::default();
        let Some(memory) = nbt.get("ram").and_then(|t| unhex(t)) else {
            return cpu;
        };
        if memory.len() == ONBOARD {
            cpu.memory = memory;
        }
        let number = |key: &str, or: i64| nbt.get(key).and_then(|v| v.parse().ok()).unwrap_or(or);
        let word = |key: &str| number(key, 0) as u16;
        cpu.por = word("por");
        cpu.brk = word("brk");
        let modes = number("efl", 0b11001);
        cpu.flags.e = false;
        cpu.set_status(number("fl", 0) as u8);
        cpu.flags.e = modes & 1 != 0;
        cpu.mmu_open = modes & 2 != 0;
        cpu.mmu_share = modes & 4 != 0;
        cpu.flags.m = modes & 8 != 0;
        cpu.flags.x = modes & 16 != 0;
        cpu.sp = word("rsp");
        cpu.pc = word("rpc");
        cpu.a = word("ra");
        cpu.b = 0;
        if cpu.flags.m {
            cpu.split_a();
        }
        cpu.x = word("rx");
        cpu.y = word("ry");
        cpu.d = word("rd");
        cpu.r = word("rr");
        cpu.i = word("ri");
        cpu.mmu_window = word("mmrb");
        cpu.mmu_shared = word("mmrbw");
        cpu.mmu_device = number("mmra", 0) as u8;
        cpu.cycles = number("cyc", -1) as i32;
        cpu.rtc = number("rtct", 0) as u32;
        cpu.disk_id = number("b0", 2) as u8;
        cpu.console_id = number("b1", 1) as u8;
        cpu.bus_id = number("rbaddr", 0) as u8;
        cpu
    }
}
