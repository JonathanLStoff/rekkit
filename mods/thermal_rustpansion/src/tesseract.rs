//! Thermal Rustpansion Tesseract as pure rules. A tesseract on a frequency links every other
//! tesseract on the same frequency and channel, in any dimension. For energy (RF), fluid and items
//! it sends, receives, does both or is blocked. A receiver hands what it gets to the machines on
//! its own faces. Nothing here touches a world: the caller supplies what each target accepts
//! through a closure and removes from its source only what the function reports as moved.
//!
//! Transfer loss is 0% (`planning/classic-bug-policy.md` section 8). The original has no loss on
//! this path, so none is applied.

use std::collections::HashMap;

use rekkit_core::frequency::ChannelOwner;
use rekkit_core::inventory::ItemStack;
use rekkit_core::side::Direction;
use serde::{Deserialize, Serialize};

use crate::machine::Redstone;

/// Highest frequency a public tesseract can be set to (`TileTesseract.setFrequency`).
pub const MAX_FREQUENCY: u16 = 999;

/// Who may link to a tesseract (`ISecurable.AccessMode`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Access {
    Public,
    Friends,
    Private,
}

impl Access {
    /// `AccessMode.isPublic()`. Its body is not in the decompiled tree (`cofh.api` is absent), so
    /// mapping `Public` to true is an assumption.
    pub const fn is_public(self) -> bool {
        matches!(self, Self::Public)
    }
}

/// The four per-kind transfer modes, in the original's ordinal order (`TransferMode`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum TransferMode {
    Send = 0,
    #[default]
    Recv = 1,
    SendRecv = 2,
    Blocked = 3,
}

impl TransferMode {
    /// `TileTesseract.modeSendX`.
    pub const fn can_send(self) -> bool {
        matches!(self, Self::Send | Self::SendRecv)
    }

    /// `TileTesseract.modeReceiveX`.
    pub const fn can_receive(self) -> bool {
        matches!(self, Self::Recv | Self::SendRecv)
    }

    /// `incXMode`: wraps 3 to 0.
    pub const fn next(self) -> Self {
        match self {
            Self::Send => Self::Recv,
            Self::Recv => Self::SendRecv,
            Self::SendRecv => Self::Blocked,
            Self::Blocked => Self::Send,
        }
    }

    /// `decXMode`: wraps 0 to 3.
    pub const fn prev(self) -> Self {
        match self {
            Self::Send => Self::Blocked,
            Self::Recv => Self::Send,
            Self::SendRecv => Self::Recv,
            Self::Blocked => Self::SendRecv,
        }
    }
}

/// The three things a tesseract carries.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TransferKind {
    Energy,
    Fluid,
    Item,
}

/// Round-robin positions, saved per block (`Energy.Adj`, `Energy.Rem` and the fluid and item pairs).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Trackers {
    pub energy_adjacent: usize,
    pub energy_remote: usize,
    pub fluid_adjacent: usize,
    pub fluid_remote: usize,
    pub item_adjacent: usize,
    pub item_remote: usize,
}

/// A block position: the dimension id and the block coordinates.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Pos {
    pub dim: String,
    pub xyz: [i32; 3],
}

/// What a network is keyed by: the channel (public, or one owner's) and the frequency.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct NetworkKey {
    pub channel: ChannelOwner,
    pub frequency: u16,
}

/// One tesseract block's state.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Tesseract {
    /// Owner name. A non-public tesseract's channel is this name in lower case.
    pub owner: String,
    pub access: Access,
    /// `None` is the original's `frequency == -1`.
    pub frequency: Option<u16>,
    pub energy_mode: TransferMode,
    pub fluid_mode: TransferMode,
    pub item_mode: TransferMode,
    pub redstone: Redstone,
    /// Set by the caller from the block's redstone input (`TileRSControl.isPowered`).
    pub powered: bool,
    /// The one-slot item buffer (`inventory[0]`). Items that cannot leave stay here.
    pub item_buffer: Option<ItemStack>,
    pub trackers: Trackers,
}

/// Which faces hold a target (`true`), indexed by `Direction as usize`.
pub type Faces = [bool; 6];

impl Tesseract {
    pub fn new(owner: impl Into<String>, access: Access) -> Self {
        Self {
            owner: owner.into(),
            access,
            frequency: None,
            energy_mode: TransferMode::Recv,
            fluid_mode: TransferMode::Recv,
            item_mode: TransferMode::Recv,
            redstone: Redstone::Disabled,
            powered: false,
            item_buffer: None,
            trackers: Trackers::default(),
        }
    }

    /// `TileTesseract.getChannelString`: `_public_`, or the owner's name in lower case.
    pub fn channel(&self) -> ChannelOwner {
        if self.access.is_public() {
            ChannelOwner::Public
        } else {
            ChannelOwner::Private(self.owner.to_lowercase())
        }
    }

    pub fn network_key(&self) -> Option<NetworkKey> {
        self.frequency.map(|frequency| NetworkKey {
            channel: self.channel(),
            frequency,
        })
    }

    /// `TileTesseract.setAccess`. The frequency is kept; re-sync the `Network` afterwards.
    pub fn set_access(&mut self, access: Access) {
        self.access = access;
    }

    /// `TileTesseract.setFrequency`: only a public tesseract takes a frequency, 0 to 999. A
    /// non-public tesseract gets its frequency through [`Tesseract::apply_tile_info`] instead.
    pub fn set_frequency(&mut self, frequency: u16) -> bool {
        if !self.access.is_public() || frequency > MAX_FREQUENCY {
            return false;
        }
        self.frequency = Some(frequency);
        true
    }

    /// `TileTesseract.clearFrequency`: only a public tesseract can clear.
    pub fn clear_frequency(&mut self) -> bool {
        if !self.access.is_public() {
            return false;
        }
        self.frequency = None;
        true
    }

    pub fn mode(&self, kind: TransferKind) -> TransferMode {
        match kind {
            TransferKind::Energy => self.energy_mode,
            TransferKind::Fluid => self.fluid_mode,
            TransferKind::Item => self.item_mode,
        }
    }

    /// `incXMode` (`forward`) or `decXMode`.
    pub fn cycle_mode(&mut self, kind: TransferKind, forward: bool) {
        let mode = match kind {
            TransferKind::Energy => &mut self.energy_mode,
            TransferKind::Fluid => &mut self.fluid_mode,
            TransferKind::Item => &mut self.item_mode,
        };
        *mode = if forward { mode.next() } else { mode.prev() };
    }

    /// The redstone rule every entry point checks (`redstoneControlOrDisable`).
    fn redstone_ok(&self) -> bool {
        self.redstone.allows(self.powered)
    }

    /// Frequency set, redstone passes and this kind may send.
    fn can_send(&self, kind: TransferKind) -> bool {
        self.frequency.is_some() && self.redstone_ok() && self.mode(kind).can_send()
    }

    /// `TileTesseract.handleTileInfoPacket` (`TILE_INFO`): the client's `setTileInfo` / `setAccess`
    /// sends modes, access and frequency, and the server takes all of them with no access check.
    /// `frequency: None` is the original's `-1`. The original accepts any int here; `u16` is the
    /// limit this port can hold. Owner checks, if any, live in the packet layer (not in the tree).
    pub fn apply_tile_info(&mut self, info: TileInfo) {
        self.energy_mode = info.energy_mode;
        self.fluid_mode = info.fluid_mode;
        self.item_mode = info.item_mode;
        self.access = info.access;
        self.frequency = info.frequency;
    }

    /// `TileTesseract.receiveEnergy(int, boolean)`, called by a sender on the network. Hands RF to
    /// the energy machines on this tesseract's faces, in tracker order, and returns the amount
    /// taken. `push(face, amount)` returns what that machine accepted.
    pub fn receive_energy(
        &mut self,
        amount: u64,
        faces: Faces,
        push: impl FnMut(Direction, u64) -> u64,
    ) -> u64 {
        if !self.redstone_ok() || !self.energy_mode.can_receive() {
            return 0;
        }
        let moved = spread(amount, self.trackers.energy_adjacent, faces, push);
        advance(&mut self.trackers.energy_adjacent, faces);
        moved
    }

    /// `TileTesseract.receiveFluid`, the fluid analogue of [`Tesseract::receive_energy`].
    pub fn receive_fluid(
        &mut self,
        amount: u64,
        faces: Faces,
        push: impl FnMut(Direction, u64) -> u64,
    ) -> u64 {
        if !self.redstone_ok() || !self.fluid_mode.can_receive() {
            return 0;
        }
        let moved = spread(amount, self.trackers.fluid_adjacent, faces, push);
        advance(&mut self.trackers.fluid_adjacent, faces);
        moved
    }

    /// `TileTesseract.receiveItem`. `accepts` marks faces whose neighbour takes items
    /// (`isAdjacentInventory`); `adjacent` marks faces that advance the item tracker
    /// (`isAdjacentOutput`). `push(face, stack)` returns how many of `stack.count` were taken.
    pub fn receive_item(
        &mut self,
        stack: &ItemStack,
        accepts: Faces,
        adjacent: Faces,
        mut push: impl FnMut(Direction, &ItemStack) -> u32,
    ) -> u32 {
        if !self.redstone_ok() || !self.item_mode.can_receive() {
            return 0;
        }
        let moved = spread(
            u64::from(stack.count),
            self.trackers.item_adjacent,
            accepts,
            |face, n| {
                let mut part = stack.clone();
                part.count = n as u32;
                u64::from(push(face, &part))
            },
        );
        advance(&mut self.trackers.item_adjacent, adjacent);
        moved as u32
    }

    /// `TileTesseract.receiveEnergy(ForgeDirection, int, boolean)`: an adjacent machine pushes RF
    /// into this tesseract, which offers it to the network. Returns the amount taken.
    /// `from` is this tesseract's own position; `accept(target, amount)` returns what that
    /// target took. The source never receives its own transfer.
    pub fn push_energy(
        &mut self,
        from: &Pos,
        net: &Network,
        amount: u64,
        accept: impl FnMut(&Pos, u64) -> u64,
    ) -> u64 {
        if !self.can_send(TransferKind::Energy) {
            return 0;
        }
        let Some(key) = self.network_key() else {
            return 0;
        };
        offer(
            net.linked(&key),
            &mut self.trackers.energy_remote,
            amount,
            skip_source(from, accept),
        )
    }

    /// `TileTesseract.fill`: an adjacent machine pushes fluid (in mB) into this tesseract.
    pub fn push_fluid(
        &mut self,
        from: &Pos,
        net: &Network,
        amount: u64,
        accept: impl FnMut(&Pos, u64) -> u64,
    ) -> u64 {
        if !self.can_send(TransferKind::Fluid) {
            return 0;
        }
        let Some(key) = self.network_key() else {
            return 0;
        };
        offer(
            net.linked(&key),
            &mut self.trackers.fluid_remote,
            amount,
            skip_source(from, accept),
        )
    }

    /// `TileTesseract.canInsertItem` followed by `setInventorySlotContents`, which sends at once.
    /// Whatever the network does not take stays in the buffer, so a successful insert takes the
    /// whole stack. On `Err` the stack is returned untouched.
    pub fn insert_item(
        &mut self,
        from: &Pos,
        net: &Network,
        stack: ItemStack,
        accept: impl FnMut(&Pos, &ItemStack) -> u32,
    ) -> Result<(), ItemStack> {
        if !self.can_send(TransferKind::Item) || self.item_buffer.is_some() {
            return Err(stack);
        }
        let moved = self.offer_items(from, net, &stack, accept);
        let mut left = stack;
        left.count -= moved;
        if left.count > 0 {
            self.item_buffer = Some(left);
        }
        Ok(())
    }

    /// `TileTesseract.func_145845_h` (tick): sends the buffered stack. Returns how many left it.
    /// The caller paces the calls; the original has no mode check here.
    pub fn flush_items(
        &mut self,
        from: &Pos,
        net: &Network,
        accept: impl FnMut(&Pos, &ItemStack) -> u32,
    ) -> u32 {
        let Some(stack) = self.item_buffer.clone() else {
            return 0;
        };
        let moved = self.offer_items(from, net, &stack, accept);
        if let Some(buffered) = self.item_buffer.as_mut() {
            buffered.count -= moved;
            if buffered.count == 0 {
                self.item_buffer = None;
            }
        }
        moved
    }

    fn offer_items(
        &mut self,
        from: &Pos,
        net: &Network,
        stack: &ItemStack,
        mut accept: impl FnMut(&Pos, &ItemStack) -> u32,
    ) -> u32 {
        let Some(key) = self.network_key() else {
            return 0;
        };
        let moved = offer(
            net.linked(&key),
            &mut self.trackers.item_remote,
            u64::from(stack.count),
            |target, n| {
                if target == from {
                    return 0;
                }
                let mut part = stack.clone();
                part.count = n as u32;
                u64::from(accept(target, &part))
            },
        );
        moved as u32
    }
}

/// The `TILE_INFO` packet body (`TileTesseract.setTileInfo`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct TileInfo {
    pub energy_mode: TransferMode,
    pub fluid_mode: TransferMode,
    pub item_mode: TransferMode,
    pub access: Access,
    pub frequency: Option<u16>,
}

/// Every tesseract on each network key, in the order they were synced.
#[derive(Debug, Default)]
pub struct Network {
    links: HashMap<NetworkKey, Vec<Pos>>,
    keys: HashMap<Pos, NetworkKey>,
}

impl Network {
    /// Re-indexes one tesseract after a change to its frequency, access or nothing at all.
    pub fn sync(&mut self, pos: &Pos, tesseract: &Tesseract) {
        self.remove(pos);
        if let Some(key) = tesseract.network_key() {
            self.links.entry(key.clone()).or_default().push(pos.clone());
            self.keys.insert(pos.clone(), key);
        }
    }

    /// Drops a tesseract from the index (`removeFromRegistry`), on break or unload.
    pub fn remove(&mut self, pos: &Pos) {
        if let Some(key) = self.keys.remove(pos) {
            if let Some(list) = self.links.get_mut(&key) {
                list.retain(|p| p != pos);
                if list.is_empty() {
                    self.links.remove(&key);
                }
            }
        }
    }

    /// Every tesseract on `key`, the source included.
    pub fn linked(&self, key: &NetworkKey) -> &[Pos] {
        self.links.get(key).map_or(&[], Vec::as_slice)
    }
}

/// Offers `amount` to `targets` in turn and returns what was accepted. The walk starts one past
/// the sender's remote tracker and wraps round, as in `sendEnergy`, `sendFluid` and `sendItem`.
/// The tracker moves to the target that took the last of the amount.
fn offer(
    targets: &[Pos],
    tracker: &mut usize,
    amount: u64,
    mut accept: impl FnMut(&Pos, u64) -> u64,
) -> u64 {
    let n = targets.len();
    if amount == 0 || n == 0 {
        return 0;
    }
    *tracker = (*tracker + 1) % n;
    let mut left = amount;
    let mut i = *tracker;
    while i < n && left > 0 {
        left -= accept(&targets[i], left).min(left);
        if left == 0 {
            *tracker = i;
        }
        i += 1;
    }
    let mut j = 0;
    while j < n && j < *tracker && left > 0 {
        left -= accept(&targets[j], left).min(left);
        if left == 0 {
            *tracker = j;
        }
        j += 1;
    }
    amount - left
}

/// Wraps an acceptor so the sender never takes its own transfer. The source still counts in
/// the tracker walk, as it does in the original's list.
fn skip_source<'a>(
    from: &'a Pos,
    mut accept: impl FnMut(&Pos, u64) -> u64 + 'a,
) -> impl FnMut(&Pos, u64) -> u64 + 'a {
    move |target, n| if target == from { 0 } else { accept(target, n) }
}

/// Hands `amount` to the faces in `mask` in tracker order, as `receiveEnergy` does, and returns
/// the amount taken.
fn spread(
    amount: u64,
    tracker: usize,
    mask: Faces,
    mut push: impl FnMut(Direction, u64) -> u64,
) -> u64 {
    let mut left = amount;
    for side in (tracker..6).chain(0..tracker.min(6)) {
        if left == 0 {
            break;
        }
        if mask[side] {
            left -= push(Direction::ALL[side], left).min(left);
        }
    }
    amount - left
}

/// `incrXTrackerAdjacent`: moves the tracker to the next face that holds a target, wrapping.
fn advance(tracker: &mut usize, mask: Faces) {
    *tracker += 1;
    if let Some(side) = (*tracker..6).find(|&s| mask[s]) {
        *tracker = side;
        return;
    }
    *tracker %= 6;
    if let Some(side) = (0..*tracker).find(|&s| mask[s]) {
        *tracker = side;
        return;
    }
    *tracker = 0;
}
