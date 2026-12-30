//! The gzip wrapping of the files of the store: NBT editors expect it, and one that saved a file
//! again has compressed it. What is written here is wrapped only, not made smaller.

const MAGIC: [u8; 3] = [0x1F, 0x8B, 8];
const CHECKSUM: u8 = 2;
const EXTRA: u8 = 4;
const NAME: u8 = 8;
const COMMENT: u8 = 16;

/// The most a block that is not compressed holds.
const BLOCK: usize = 0xFFFF;

/// The order in which a block gives the lengths of the codes of its lengths.
const ORDER: [usize; 19] = [
    16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15,
];

pub fn pack(data: &[u8]) -> Vec<u8> {
    let mut packed = Vec::with_capacity(data.len() + 32);
    packed.extend(MAGIC);
    // No flags, no time, no system.
    packed.extend([0, 0, 0, 0, 0, 0, 255]);
    let mut left = data;
    loop {
        let (block, rest) = left.split_at(left.len().min(BLOCK));
        let length = block.len() as u16;
        packed.push(rest.is_empty().into());
        packed.extend(length.to_le_bytes());
        packed.extend((!length).to_le_bytes());
        packed.extend(block);
        if rest.is_empty() {
            break;
        }
        left = rest;
    }
    packed.extend(checksum(data).to_le_bytes());
    packed.extend((data.len() as u32).to_le_bytes());
    packed
}

/// None if it is damaged or holds more than `most` bytes.
pub fn unpack(packed: &[u8], most: usize) -> Option<Vec<u8>> {
    let mut bits = Bits::new(body(packed)?);
    let mut data = Vec::new();
    loop {
        let is_last = bits.take(1)? == 1;
        match bits.take(2)? {
            0 => bits.copy(&mut data, most)?,
            1 => inflate(&mut bits, &Code::plain(), &mut data, most)?,
            2 => {
                let codes = codes(&mut bits)?;
                inflate(&mut bits, &codes, &mut data, most)?;
            }
            _ => return None,
        }
        if is_last {
            break;
        }
    }
    let end = bits.rest().get(..8)?;
    let (sum, length) = end.split_at(4);
    let whole = sum == checksum(&data).to_le_bytes() && length == (data.len() as u32).to_le_bytes();
    whole.then_some(data)
}

/// What follows the header.
fn body(packed: &[u8]) -> Option<&[u8]> {
    let rest = packed.strip_prefix(&MAGIC)?;
    let flags = *rest.first()?;
    let mut rest = rest.get(7..)?;
    if flags & EXTRA != 0 {
        let length = u16::from_le_bytes([*rest.first()?, *rest.get(1)?]);
        rest = rest.get(2 + usize::from(length)..)?;
    }
    for text in [NAME, COMMENT] {
        if flags & text != 0 {
            let end = rest.iter().position(|&byte| byte == 0)?;
            rest = &rest[end + 1..];
        }
    }
    if flags & CHECKSUM != 0 {
        rest = rest.get(2..)?;
    }
    Some(rest)
}

fn checksum(data: &[u8]) -> u32 {
    !data.iter().fold(!0, |sum, &byte| {
        (0..8).fold(sum ^ u32::from(byte), |sum, _| {
            (sum >> 1) ^ (0xEDB8_8320 & (sum & 1).wrapping_neg())
        })
    })
}

struct Bits<'a> {
    data: &'a [u8],
    /// In bits, the lowest of each byte first.
    at: usize,
}

impl<'a> Bits<'a> {
    fn new(data: &'a [u8]) -> Self {
        Self { data, at: 0 }
    }

    fn take(&mut self, count: usize) -> Option<usize> {
        let mut value = 0;
        for bit in 0..count {
            let byte = *self.data.get(self.at / 8)?;
            value |= usize::from(byte >> (self.at % 8) & 1) << bit;
            self.at += 1;
        }
        Some(value)
    }

    /// From the next whole byte on.
    fn rest(&self) -> &'a [u8] {
        self.data.get(self.at.div_ceil(8)..).unwrap_or_default()
    }

    /// A block that is not compressed.
    fn copy(&mut self, data: &mut Vec<u8>, most: usize) -> Option<()> {
        let rest = self.rest();
        let length = u16::from_le_bytes([*rest.first()?, *rest.get(1)?]);
        let check = u16::from_le_bytes([*rest.get(2)?, *rest.get(3)?]);
        let block = rest.get(4..4 + usize::from(length))?;
        if check != !length || data.len() + block.len() > most {
            return None;
        }
        data.extend(block);
        self.at = self.at.next_multiple_of(8) + (4 + block.len()) * 8;
        Some(())
    }
}

/// A Huffman code: how many symbols have a code of each length, and the symbols by their codes.
struct Code {
    counts: [usize; 16],
    symbols: Vec<usize>,
}

impl Code {
    fn new(lengths: &[usize]) -> Option<Self> {
        let mut counts = [0; 16];
        for &length in lengths {
            counts[length] += 1;
        }
        counts[0] = 0;
        let mut free = 1_usize;
        for count in &counts[1..] {
            free = (free * 2).checked_sub(*count)?;
        }
        let mut symbols: Vec<usize> = (0..lengths.len()).filter(|&s| lengths[s] > 0).collect();
        symbols.sort_by_key(|&symbol| lengths[symbol]);
        Some(Self { counts, symbols })
    }

    /// The codes of lengths and distances that need not be sent.
    fn plain() -> [Self; 2] {
        let mut lengths = [8; 288];
        lengths[144..256].fill(9);
        lengths[256..280].fill(7);
        let code = |lengths: &[usize]| {
            Self::new(lengths).unwrap_or(Self {
                counts: [0; 16],
                symbols: Vec::new(),
            })
        };
        [code(&lengths), code(&[5; 30])]
    }

    fn read(&self, bits: &mut Bits) -> Option<usize> {
        let (mut code, mut first, mut index) = (0, 0, 0);
        for count in &self.counts[1..] {
            code |= bits.take(1)?;
            if code < first + count {
                return self.symbols.get(index + code - first).copied();
            }
            index += count;
            first = (first + count) * 2;
            code *= 2;
        }
        None
    }
}

/// The codes a block brings with it.
fn codes(bits: &mut Bits) -> Option<[Code; 2]> {
    let literals = bits.take(5)? + 257;
    let distances = bits.take(5)? + 1;
    let sent = bits.take(4)? + 4;
    let mut lengths = [0; 19];
    for &place in &ORDER[..sent] {
        lengths[place] = bits.take(3)?;
    }
    let code = Code::new(&lengths)?;
    let mut lengths = Vec::new();
    while lengths.len() < literals + distances {
        let (length, times) = match code.read(bits)? {
            16 => (*lengths.last()?, bits.take(2)? + 3),
            17 => (0, bits.take(3)? + 3),
            18 => (0, bits.take(7)? + 11),
            length => (length, 1),
        };
        lengths.extend(std::iter::repeat_n(length, times));
    }
    let (literals, rest) = lengths.split_at(literals);
    Some([Code::new(literals)?, Code::new(rest.get(..distances)?)?])
}

fn inflate(bits: &mut Bits, codes: &[Code; 2], data: &mut Vec<u8>, most: usize) -> Option<()> {
    let [literals, distances] = codes;
    loop {
        let symbol = literals.read(bits)?;
        let length = match symbol {
            0..=255 => {
                data.push(symbol as u8);
                if data.len() > most {
                    return None;
                }
                continue;
            }
            256 => return Some(()),
            285 => 258,
            257..=264 => symbol - 254,
            265..=284 => {
                let extra = (symbol - 261) / 4;
                ((4 + (symbol - 265) % 4) << extra) + 3 + bits.take(extra)?
            }
            _ => return None,
        };
        let back = match distances.read(bits)? {
            near @ 0..=3 => near + 1,
            far @ 4..=29 => {
                let extra = far / 2 - 1;
                ((2 + far % 2) << extra) + 1 + bits.take(extra)?
            }
            _ => return None,
        };
        let from = data.len().checked_sub(back)?;
        if data.len() + length > most {
            return None;
        }
        // It may reach into what it writes.
        for index in from..from + length {
            data.push(data[index]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MOST: usize = 1 << 20;

    #[test]
    fn what_is_packed_comes_back() {
        for length in [0, 1, 1000, BLOCK, BLOCK + 1, 3 * BLOCK] {
            let data: Vec<u8> = (0..length).map(|index| (index * 7) as u8).collect();
            assert_eq!(unpack(&pack(&data), MOST), Some(data));
        }
    }

    #[test]
    fn the_checksum_is_that_of_gzip() {
        assert_eq!(checksum(b"123456789"), 0xCBF4_3926);
    }

    /// `gzip.compress(b"grave grave grave grave", mtime=0)` of Python.
    #[test]
    fn a_short_file_of_another_program_is_read() {
        let packed = [
            31, 139, 8, 0, 0, 0, 0, 0, 2, 10, 75, 47, 74, 44, 75, 85, 72, 71, 39, 1, 121, 228, 252,
            3, 23, 0, 0, 0,
        ];
        let data = unpack(&packed, MOST);
        assert_eq!(data.as_deref(), Some(&b"grave grave grave grave"[..]));
    }

    /// `gzip.compress(text, 9, mtime=0)` of Python: a block that brings its own codes.
    #[test]
    fn a_long_file_of_another_program_is_read() {
        let packed = [
            31, 139, 8, 0, 0, 0, 0, 0, 2, 10, 61, 144, 59, 14, 131, 64, 12, 5, 175, 178, 7, 72,
            129, 237, 253, 176, 92, 38, 85, 10, 36, 80, 10, 184, 191, 18, 164, 55, 46, 223, 200,
            159, 177, 175, 227, 123, 151, 101, 43, 251, 253, 57, 223, 203, 171, 92, 79, 54, 101,
            83, 118, 229, 170, 28, 202, 83, 185, 82, 223, 5, 154, 128, 55, 129, 46, 16, 84, 12, 70,
            50, 99, 21, 232, 44, 153, 2, 43, 22, 134, 102, 0, 240, 116, 122, 44, 77, 7, 4, 215,
            225, 16, 108, 19, 96, 27, 185, 9, 221, 158, 53, 248, 78, 46, 50, 132, 35, 117, 48, 30,
            252, 209, 49, 54, 230, 56, 202, 141, 46, 71, 121, 242, 26, 71, 185, 254, 207, 250, 1,
            181, 147, 182, 139, 160, 1, 0, 0,
        ];
        let text: String = (0..24)
            .map(|slot| format!("slot {slot}: item_{}, ", slot * slot % 97))
            .collect();
        assert_eq!(unpack(&packed, MOST), Some(text.into_bytes()));
    }

    #[test]
    fn a_damaged_file_gives_nothing() {
        let whole = pack(b"a sword and a pickaxe");
        for end in 0..whole.len() {
            assert_eq!(unpack(&whole[..end], MOST), None);
        }
        for at in 10..whole.len() {
            let mut damaged = whole.clone();
            damaged[at] ^= 0x55;
            assert_eq!(unpack(&damaged, MOST), None, "byte {at}");
        }
        assert_eq!(unpack(b"{\"not\": \"gzip\"}", MOST), None);
    }

    #[test]
    fn a_file_that_would_fill_the_memory_is_refused() {
        assert_eq!(unpack(&pack(&[0; 1000]), 999), None);
        assert!(unpack(&pack(&[0; 1000]), 1000).is_some());
    }
}
