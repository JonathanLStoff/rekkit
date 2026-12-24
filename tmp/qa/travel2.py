files={}
def load(p): files.setdefault(p,open(p).read())
def r(p,a,b):
    load(p); assert files[p].count(a)==1,(p,a,files[p].count(a)); files[p]=files[p].replace(a,b)
S='mods/redpower_2/src/machines/retriever.rs'
r(S,"""        // Must enter from the front input face in ENTER state
        if side != self.input_side() || state != TUBE_STATE_ENTER {
            return false;
        }

        if self.voltage < RETRIEVER_MIN_VOLTAGE {
            return false;
        }
""","""        // What it asked for comes in at its front, one at a time; it was paid for when it left.
        if side != self.input_side() || state != TUBE_STATE_RETRIEVE || !self.buffer.is_empty() {
            return false;
        }
""")
r(S,"""        let count = item.count;
        let color = color_to_tag(self.color);
        self.buffer.add_new_color(item, color);
        self.draw_power(RETRIEVER_POWER_PER_ITEM * count);
        true
    }
""","""        let color = color_to_tag(self.color);
        self.buffer.add_new_color(item, color);
        true
    }
""")
r(S,"""    /// Extract matching items from adjacent inventory slice or network.
""","""    /// `InRouteFinder`: takes what matches out of an inventory on the network, for the tube beside
    /// that inventory to bring here. The buffer stays as it is.
    pub fn retrieve(
        &mut self,
        inv: &mut Slots,
        range: SlotRange,
        cat: &dyn ItemCatalog,
    ) -> Option<ItemStack> {
        let kept = std::mem::take(&mut self.buffer);
        self.handle_extract(inv, range, cat);
        let got = std::mem::replace(&mut self.buffer, kept);
        got.last().map(|b| b.item.clone())
    }

    /// Extract matching items from adjacent inventory slice or network.
""")
for base in ('mods/redpower_2/native/','mods/redpower_2/hooks/src/glue/'):
    T=base+'tubes.rs'; L=base+'logistics.rs'; M=base+'machines.rs'
    r(T,"/// `item` arriving by tube at side `side` of the machine at `at`, in tube state `state`: how","""/// An item on its way: with `priority`, only managers may take it (`TubeItem.priority`).
struct Parcel {
    item: BufferedItem,
    priority: u32,
}

/// `item` arriving by tube at side `side` of the machine at `at`, in tube state `state`: how""")
    r(T,"""    side: Direction,
    item: &BufferedItem,
    state: i32,
    real: bool,
) -> Option<u32> {
""","""    side: Direction,
    parcel: &Parcel,
    state: i32,
    real: bool,
) -> Option<u32> {
    let item = &parcel.item;
""")
    r(T,"super::machines::manager_accept(game, at, item, real)","super::machines::manager_accept(game, at, item, parcel.priority, real)")
    r(T,"""    if state != TUBE_STATE_ENTER {
        return Some(0);
    }
""","""    let retrieved = state == i32::from(MODE_RETRIEVE) && block == "redpower_2:retriever";
    if state != TUBE_STATE_ENTER && !retrieved {
        return Some(0);
    }
""")
    r(T,"""        "redpower_2:sorting_machine" => {
            let volts""","""        "redpower_2:retriever" => {
            let mut t = super::logistics::load_retriever(&e, back);
            let took = t.tube_item_enter(side, state, stack, item.color, &PlainCatalog);
            if took {
                super::logistics::save_retriever(t, &mut e);
            }
            if took { all } else { 0 }
        }
        // It leaves alone what a manager asked for.
        "redpower_2:sorting_machine" if parcel.priority == 0 => {
            let volts""")
    r(T,"    item: &BufferedItem,\n    mode: u8,\n) -> Option<u8> {\n    let color = tag_to_color(item.color);","    parcel: &Parcel,\n    mode: u8,\n) -> Option<u8> {\n    let item = &parcel.item;\n    let color = tag_to_color(item.color);")
    r(T,"enter(game, next, side, item, i32::from(mode), false)","enter(game, next, side, parcel, i32::from(mode), false)")
    r(T,"                    Some(n) => n > 0,\n","                    Some(n) => n > 0,\n                    None if mode == MODE_RETRIEVE || parcel.priority > 0 => false,\n")
    r(T,"pub fn send(game: &mut Game, from: [i32; 3], entry: [i32; 3], item: &mut BufferedItem) {\n","""pub fn send(game: &mut Game, from: [i32; 3], entry: [i32; 3], item: &mut BufferedItem) {
    if forward(game, from, entry, item, 0) {
        item.item.count = 0;
    }
}

/// `send`, for the managers of `priority` or more only unless that is 0. Whether it went.
pub fn forward(
    game: &mut Game,
    from: [i32; 3],
    entry: [i32; 3],
    item: &BufferedItem,
    priority: u32,
) -> bool {
    let parcel = Parcel {
        item: item.clone(),
        priority,
    };
""")
    r(T,"""    let Some(n) = (0..6).find(toward) else {
        return;
    };
    if way(game, from, 1 << n, n, item, MODE_NORMAL).is_none() {
        return;
    }
""","""    let Some(n) = (0..6).find(toward) else {
        return false;
    };
    if way(game, from, 1 << n, n, &parcel, MODE_NORMAL).is_none() {
        return false;
    }
""")
    r(T,"""    ti.color = tag_to_color(item.color);
    if put(game, entry, ti) {
        item.item.count = 0;
    }
}
""","""    ti.color = tag_to_color(item.color);
    ti.priority = priority as i32;
    put(game, entry, ti)
}

/// `item`, just taken out of the container across side `side` of the tube at `at`, starts on its
/// way to the retriever that asked for it. Whether that tube could take it.
pub fn retrieve(game: &mut Game, at: [i32; 3], side: Direction, item: rp2::ItemStack) -> bool {
    let block = game.native_block(at);
    if weight(&block).is_none() || block == "redpower_2:accelerator" {
        return false;
    }
    let side = Direction::ALL.iter().position(|&d| d == side).unwrap_or(0);
    let mut ti = TubeItem::new(side as u8, item);
    ti.mode = MODE_RETRIEVE;
    put(game, at, ti)
}
""")
    r(T,"fn buffered(ti: &TubeItem) -> BufferedItem {\n    BufferedItem {\n        item: ti.item.clone(),\n        color: color_to_tag(ti.color),\n    }\n}","fn parcel(ti: &TubeItem) -> Parcel {\n    Parcel {\n        item: BufferedItem {\n            item: ti.item.clone(),\n            color: color_to_tag(ti.color),\n        },\n        priority: ti.priority.max(0) as u32,\n    }\n}")
    files[T]=files[T].replace("&buffered(ti)","&parcel(ti)").replace("MODE_NORMAL, Tube}","MODE_NORMAL, MODE_RETRIEVE, Tube}")
    r(M,"item: &BufferedItem, real: bool) -> u32 {","item: &BufferedItem, priority: u32, real: bool) -> u32 {")
    r(M,"    let t = TileManager::load(&e.items, &e.nbt, volts(&e));\n    let source","    let t = TileManager::load(&e.items, &e.nbt, volts(&e));\n    if priority > t.priority {\n        return 0;\n    }\n    let source")
    r(M,"    want: &ItemStack,\n    to: &Source,\n","    want: &ItemStack,\n")
    r(M,"&t, want, &source)","&t, want)")
    a=files[M].index("        let moved = insert(game, to, held"); b=files[M].index("        spend(game, at, f64::from(MANAGER_POWER_PER_ITEM * moved));")
    files[M]=files[M][:a]+"""        let moved = want.count.min(held.count);
        let mut item = held.clone();
        item.count = moved;
        let item = BufferedItem {
            item,
            color: color_to_tag(other.color),
        };
        // It goes to the one that asked, past every chest on the way.
        if !super::tubes::forward(game, at, offset(at, side), &item, t.priority) {
            return false;
        }
        held.count -= moved;
        from.apply(game, &inv);
"""+files[M][b:]
    r(M,"use rp2::machines::sorter::tag_to_color;","use rp2::machines::sorter::{color_to_tag, tag_to_color};")
    r(M,"/// `doRequest`: the closest manager that gives up `want` sends it to the inventory `to`.","/// `doRequest`: the closest manager that gives up `want` sends it here through the tubes.")
    # retriever
    r(L,"""        let sources: Vec<([i32; 3], Direction)> =
            if super::tubes::weight(&game.native_block(ahead)).is_some() {""","""        let tubes = super::tubes::weight(&game.native_block(ahead)).is_some();
        let sources: Vec<([i32; 3], Direction)> =
            if tubes {""")
    r(L,"            if t.handle_extract(&mut inv, range, &PlainCatalog) {\n","""            let got = if tubes {
                let item = t.retrieve(&mut inv, range, &PlainCatalog);
                item.is_some_and(|i| super::tubes::retrieve(game, offset(at, side), opposite(side), i))
            } else {
                t.handle_extract(&mut inv, range, &PlainCatalog)
            };
            if got {
""")
r(S,"/// Input tube entry state.\npub const TUBE_STATE_ENTER: i32 = 1;","/// The tube state of what a retriever asked for.\npub const TUBE_STATE_RETRIEVE: i32 = 3;")
r(S,"    #[test]\n    fn test_retriever_voltage_gating","    #[test]\n    fn what_it_asked_for_arrives_at_its_front() {\n        let mut t = TileRetriever::new(Direction::East);\n        t.voltage = 100.0;\n        t.contents[0] = Some(ItemStack::new(\"minecraft:iron_ingot\", 1));\n        let mut inv = [Some(ItemStack::new(\"minecraft:iron_ingot\", 5))];\n        let range = SlotRange::all(1);\n        let got = t.retrieve(&mut inv, range, &PlainCatalog).expect(\"it is there\");\n        assert!(t.buffer.is_empty() && t.power_drawn > 0.0);\n        let paid = t.power_drawn;\n        let front = t.input_side();\n        let mut enter = |state| t.tube_item_enter(front, state, got.clone(), None, &PlainCatalog);\n        assert!(!enter(1), \"only what it asked for\");\n        assert!(enter(TUBE_STATE_RETRIEVE));\n        assert!(!enter(TUBE_STATE_RETRIEVE), \"one at a time\");\n        assert_eq!(t.power_drawn, paid);\n    }\n\n    #[test]\n    fn test_retriever_voltage_gating")
for base in ('mods/redpower_2/native/','mods/redpower_2/hooks/src/glue/'):
    L=base+'logistics.rs'
    r(L,"""    let mut saved = Saved::load(&e);
    let mut t = TileRetriever::new(back);
    t.read_nbt(&e.nbt);
    t.rotation = back;
    t.voltage = own.voltage;
    t.flags = MachineFlags::from_bits(saved.flags);
    t.scheduled_tick = saved.sched;
    t.contents = templates::<RETRIEVER_SLOTS>(&e.items);
    t.buffer = std::mem::take(&mut saved.buffer);
""","""    let mut t = load_retriever(&e, back);
    t.voltage = own.voltage;
""")
    r(L,"""    t.write_nbt(&mut e.nbt);
    // A blocked one""","""    // A blocked one""")
    r(L,"""    saved.buffer = t.buffer;
    saved.flags = t.flags.to_bits();
    saved.sched = t.scheduled_tick;
    saved.store(&mut e);
""","""    save_retriever(t, &mut e);
""")
    i=files[L].index('pub fn retriever(')
    files[L]=files[L][:i]+"""/// The retriever at an entity, facing its output `back`.
pub(super) fn load_retriever(e: &rp2::ModBlockEntity, back: Direction) -> TileRetriever {
    let saved = Saved::load(e);
    let mut t = TileRetriever::new(back);
    t.read_nbt(&e.nbt);
    t.rotation = back;
    t.flags = MachineFlags::from_bits(saved.flags);
    t.scheduled_tick = saved.sched;
    t.contents = templates::<RETRIEVER_SLOTS>(&e.items);
    t.buffer = saved.buffer;
    t
}

pub(super) fn save_retriever(t: TileRetriever, e: &mut rp2::ModBlockEntity) {
    t.write_nbt(&mut e.nbt);
    let saved = Saved {
        flags: t.flags.to_bits(),
        sched: t.scheduled_tick,
        buffer: t.buffer,
    };
    saved.store(e);
}

"""+files[L][i:]
for p,x in files.items(): open(p,'w').write(x)
print('written',len(files))
