//! A computer with everything it reaches: its backplane's memory and the devices on its Redbus.
//! The world side only answers what is where (`Site`); this keeps what one tick touches and says
//! afterwards what has to be written back.

use super::cpu::{Bus, El02, ONBOARD};
use super::display::Display;
use super::io_expander::IoExpander;
use crate::machine::backplane::{Backplane, MAX_BACKPLANES};
use crate::machine::disk::DiskDrive;
use crate::machines::sortron::TileSortron;
use std::collections::HashMap;

type Nbt = HashMap<String, String>;

/// A block on the Redbus.
#[derive(Debug, Clone)]
pub enum Device {
    Display(Box<Display>),
    Disk(Box<DiskDrive>),
    Io(IoExpander),
    Computer(Box<El02>),
    Sortron(Box<TileSortron>),
}

impl Device {
    /// True for the blocks that answer on the Redbus.
    pub fn is(block: &str) -> bool {
        matches!(
            block,
            "rustpower_2:display"
                | "rustpower_2:monitor"
                | "rustpower_2:disk_drive"
                | "rustpower_2:io_expander"
                | "rustpower_2:cpu"
                | "rustpower_2:sortron"
        )
    }

    pub fn load(block: &str, nbt: &Nbt) -> Option<Self> {
        Some(match block {
            "rustpower_2:display" | "rustpower_2:monitor" => {
                Self::Display(Box::new(Display::from_nbt_map(nbt)))
            }
            "rustpower_2:disk_drive" => Self::Disk(Box::new(DiskDrive::from_nbt_map(nbt))),
            "rustpower_2:io_expander" => {
                let mut io = IoExpander::new();
                io.load_nbt(nbt);
                Self::Io(io)
            }
            "rustpower_2:cpu" => Self::Computer(Box::new(El02::load(nbt))),
            "rustpower_2:sortron" => Self::Sortron(Box::new(TileSortron::from_nbt(nbt))),
            _ => return None,
        })
    }

    pub fn save(&self, nbt: &mut Nbt) {
        match self {
            Self::Display(d) => nbt.extend(d.to_nbt_map()),
            Self::Disk(d) => d.save_nbt(nbt),
            Self::Io(io) => io.save_nbt(nbt),
            Self::Computer(cpu) => cpu.save(nbt),
            Self::Sortron(s) => s.write_nbt(nbt),
        }
    }

    pub fn address(&self) -> u8 {
        match self {
            Self::Display(d) => d.rb_get_addr() as u8,
            Self::Disk(d) => d.rbaddr as u8,
            Self::Io(io) => io.rb_get_addr(),
            Self::Computer(cpu) => cpu.bus_id,
            Self::Sortron(s) => s.rb_get_addr(),
        }
    }

    pub fn set_address(&mut self, address: u8) {
        match self {
            Self::Display(d) => d.rb_set_addr(i32::from(address)),
            Self::Disk(d) => d.rbaddr = i32::from(address),
            Self::Io(io) => io.rb_set_addr(address),
            Self::Computer(cpu) => cpu.bus_id = address,
            Self::Sortron(s) => s.rb_set_addr(address),
        }
    }

    fn read(&self, reg: u8) -> u8 {
        match self {
            Self::Display(d) => d.rb_read(reg.into()),
            Self::Disk(d) => d.rb_read(reg.into()),
            Self::Io(io) => io.rb_read(reg),
            Self::Computer(cpu) => cpu.shared_read(reg),
            Self::Sortron(s) => s.rb_read(reg),
        }
    }

    fn write(&mut self, reg: u8, value: u8) {
        match self {
            Self::Display(d) => d.rb_write(reg.into(), value),
            Self::Disk(d) => d.rb_write(reg.into(), value),
            Self::Io(io) => {
                io.rb_write(reg, value);
            }
            Self::Computer(cpu) => cpu.shared_write(reg, value),
            Self::Sortron(s) => s.rb_write(reg, value),
        }
    }
}

/// The world around a computer.
pub trait Site {
    /// The backplane block `bank` + 1 steps behind the computer. The chain ends at the first
    /// None.
    fn backplane(&mut self, bank: usize) -> Option<Backplane>;
    /// The device that answers to `address`, and where it stands.
    fn device(&mut self, address: u8) -> Option<([i32; 3], Device)>;
}

/// The computer's bus for one tick.
pub struct Rig<'a, S: Site> {
    site: &'a mut S,
    /// The banks looked at so far, and whether each was written to.
    banks: Vec<(Option<Backplane>, bool)>,
    /// The addresses asked for so far.
    found: Vec<Found>,
}

struct Found {
    address: u8,
    device: Option<([i32; 3], Device)>,
    written: bool,
}

/// What a tick changed outside the computer.
#[derive(Debug, Default)]
pub struct Changes {
    pub banks: Vec<(usize, Backplane)>,
    pub devices: Vec<([i32; 3], Device)>,
}

impl<'a, S: Site> Rig<'a, S> {
    pub fn new(site: &'a mut S) -> Self {
        Self {
            site,
            banks: Vec::with_capacity(MAX_BACKPLANES),
            found: Vec::new(),
        }
    }

    fn bank(&mut self, bank: usize) -> &mut (Option<Backplane>, bool) {
        while self.banks.len() <= bank {
            let chained = self.banks.last().is_none_or(|(b, _)| b.is_some());
            let next = chained
                .then(|| self.site.backplane(self.banks.len()))
                .flatten();
            self.banks.push((next, false));
        }
        &mut self.banks[bank]
    }

    fn device(&mut self, address: u8) -> &mut Found {
        let known = self.found.iter().position(|f| f.address == address);
        let at = known.unwrap_or_else(|| {
            self.found.push(Found {
                address,
                device: self.site.device(address),
                written: false,
            });
            self.found.len() - 1
        });
        &mut self.found[at]
    }

    pub fn finish(self) -> Changes {
        let banks = self.banks.into_iter().enumerate();
        Changes {
            banks: banks
                .filter_map(|(n, (bank, written))| Some((n, bank.filter(|_| written)?)))
                .collect(),
            devices: self
                .found
                .into_iter()
                .filter(|f| f.written)
                .filter_map(|f| f.device)
                .collect(),
        }
    }
}

impl<S: Site> Bus for Rig<'_, S> {
    fn bank_read(&mut self, bank: usize, offset: usize) -> u8 {
        self.bank(bank).0.as_ref().map_or(255, |b| b.read(offset))
    }

    fn bank_write(&mut self, bank: usize, offset: usize, value: u8) {
        let (backplane, written) = self.bank(bank);
        if let Some(b) = backplane.as_mut().filter(|b| b.is_ram()) {
            b.write(offset, value);
            *written = true;
        }
    }

    fn redbus_read(&mut self, addr: u8, reg: u8) -> Option<u8> {
        let (_, device) = self.device(addr).device.as_ref()?;
        Some(device.read(reg))
    }

    fn redbus_write(&mut self, addr: u8, reg: u8, value: u8) -> bool {
        let found = self.device(addr);
        let Some((_, device)) = &mut found.device else {
            return false;
        };
        device.write(reg, value);
        found.written = true;
        true
    }
}

/// Runs `cpu` for one world tick at `site`.
pub fn tick(cpu: &mut El02, site: &mut impl Site) -> Changes {
    let mut rig = Rig::new(site);
    cpu.tick(&mut rig);
    rig.finish()
}

const _: () = assert!(ONBOARD * (MAX_BACKPLANES + 1) == 0x1_0000);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::machine::disk::FloppyDisk;

    /// A computer on a bench: display 1, drive 2 with a disk, expander 3 and some RAM modules.
    struct Bench {
        cpu: El02,
        devices: Vec<Device>,
        banks: Vec<Backplane>,
    }

    impl Site for Bench {
        fn backplane(&mut self, bank: usize) -> Option<Backplane> {
            self.banks.get(bank).cloned()
        }
        fn device(&mut self, address: u8) -> Option<([i32; 3], Device)> {
            let at = self.devices.iter().position(|d| d.address() == address)?;
            Some(([at as i32, 0, 0], self.devices[at].clone()))
        }
    }

    impl Bench {
        fn new(disk: FloppyDisk, modules: usize) -> Self {
            let mut drive = DiskDrive::new();
            drive.insert_disk(disk);
            Self {
                cpu: El02::default(),
                devices: vec![
                    Device::Display(Box::default()),
                    Device::Disk(Box::new(drive)),
                    Device::Io(IoExpander::new()),
                ],
                banks: vec![Backplane::ram(0); modules],
            }
        }

        /// One world tick of the computer and its devices. Everything goes through its saved
        /// form, as in the world.
        fn tick(&mut self) {
            let mut nbt = Nbt::new();
            self.cpu.save(&mut nbt);
            let mut cpu = El02::load(&nbt);
            assert_eq!(cpu, {
                let mut same = self.cpu.clone();
                same.settle();
                same
            });
            let changes = tick(&mut cpu, self);
            self.cpu = cpu;
            for (n, bank) in changes.banks {
                self.banks[n] = Backplane::from_nbt_map(true, &bank.to_nbt_map());
            }
            for (at, device) in changes.devices {
                self.devices[at[0] as usize] = device;
            }
            for (n, device) in self.devices.iter_mut().enumerate() {
                match device {
                    Device::Display(d) => {
                        d.tick();
                    }
                    Device::Disk(d) => {
                        d.tick_self();
                    }
                    Device::Io(io) => {
                        io.tick_step();
                    }
                    Device::Computer(_) | Device::Sortron(_) => {}
                }
                let mut nbt = Nbt::new();
                device.save(&mut nbt);
                let block = ["display", "disk_drive", "io_expander"][n];
                *device = Device::load(&format!("rustpower_2:{block}"), &nbt).unwrap();
            }
        }

        fn run(&mut self, ticks: usize) {
            for _ in 0..ticks {
                self.tick();
            }
        }

        fn display(&mut self) -> &mut Display {
            match &mut self.devices[0] {
                Device::Display(d) => d,
                _ => unreachable!(),
            }
        }

        fn text(&mut self) -> String {
            let screen = &self.display().screen;
            let rows = screen.chunks(80).map(|row| {
                let row: String = row.iter().map(|&b| (b & 0x7F) as char).collect();
                row.trim_end().to_string()
            });
            rows.collect::<Vec<_>>().join("\n").trim_end().to_string()
        }

        fn type_line(&mut self, line: &str) {
            for b in line.bytes().chain([13]) {
                self.display().push_key(b);
                self.run(8);
            }
            // Looking a word up takes the original's processor about ten ticks.
            self.run(200);
        }
    }

    #[test]
    fn a_sortron_answers_on_the_bus_and_keeps_its_registers() {
        let block = "rustpower_2:sortron";
        let mut sortron = Device::load(block, &Nbt::new()).unwrap();
        assert_eq!(sortron.address(), 4);
        sortron.set_address(9);
        let mut bench = Bench::new(FloppyDisk::new_blank(), 0);
        bench.devices.push(sortron);
        let mut rig = Rig::new(&mut bench);
        assert!(rig.redbus_write(9, 2, 5));
        assert_eq!(rig.redbus_read(9, 2), Some(5));
        assert_eq!(rig.redbus_read(4, 2), None);
        assert!(rig.redbus_write(9, 3, 1));
        let changes = rig.finish();
        let (_, device) = &changes.devices[0];
        let mut nbt = Nbt::new();
        device.save(&mut nbt);
        let kept = Device::load(block, &nbt).unwrap();
        assert_eq!((kept.address(), kept.read(2), kept.read(3)), (9, 5, 1));
    }

    #[test]
    fn forth_boots_from_its_disk_and_computes() {
        let mut bench = Bench::new(FloppyDisk::new_forth_boot(), 1);
        bench.cpu.warm_boot();
        bench.run(600);
        let text = bench.text();
        assert!(text.contains("MineOS V1.2 Initialized"), "{text:?}");
        bench.type_line("6 7 * .");
        let text = bench.text();
        assert!(text.contains("42"), "no sum: {text:?}");
        // Each backplane module adds 8 KB to what the first one leaves free.
        bench.type_line(": SQ DUP * ; 9 SQ .");
        let text = bench.text();
        assert!(text.contains("81"), "no word: {text:?}");
    }

    #[test]
    fn more_ram_modules_leave_more_free() {
        let free = |modules| {
            let mut bench = Bench::new(FloppyDisk::new_forth_boot(), modules);
            bench.cpu.warm_boot();
            bench.run(600);
            let text = bench.text();
            let at = text
                .find(" bytes free")
                .unwrap_or_else(|| panic!("{text:?}"));
            let digits = text[..at].rsplit('\n').next().unwrap_or_default();
            digits.trim().parse::<i32>().unwrap()
        };
        let one = free(1);
        assert_eq!(free(3) - one, 2 * 8192);
    }

    /// Boots Forth, types each line and returns the bench with its last answers.
    fn session(disk: FloppyDisk, lines: &[&str]) -> Bench {
        let mut bench = Bench::new(disk, 2);
        bench.cpu.warm_boot();
        bench.run(600);
        for line in lines {
            bench.type_line(line);
        }
        bench
    }

    #[test]
    fn forth_divides_loops_and_remembers() {
        let mut bench = session(
            FloppyDisk::new_forth_boot(),
            &[
                "0 7 - 2 /MOD . .",
                ": T 5 0 DO I . LOOP ;",
                "T",
                "VARIABLE V 77 V !",
                "V @ .",
            ],
        );
        let text = bench.text();
        // Floored: -7 = 2 * -4 + 1.
        for answer in ["-4 1", "0 1 2 3 4", "77"] {
            assert!(text.contains(answer), "no {answer}: {text}");
        }
        // The disk's own slip, kept: its `/` drops the quotient and `MOD` the remainder.
        bench.type_line("100 7 / .");
        assert!(bench.text().contains("100 7 / . 2"));
    }

    #[test]
    fn forth_drives_the_io_expander() {
        let mut bench = session(FloppyDisk::new_forth_boot(), &["HEX 8001 IOX!"]);
        let Device::Io(io) = &mut bench.devices[2] else {
            unreachable!()
        };
        assert_eq!(io.w_buf, 0x8001);
        io.sample_inputs(|n| n == 4);
        bench.type_line("IOX@ .");
        assert!(bench.text().contains("IOX@ . 10"), "{}", bench.text());
    }

    #[test]
    fn without_a_disk_the_boot_loader_keeps_waiting() {
        let mut bench = Bench::new(FloppyDisk::new_blank(), 1);
        bench.devices[1] = Device::Disk(Box::default());
        bench.cpu.warm_boot();
        bench.run(100);
        assert_eq!(bench.text(), "");
    }
}
