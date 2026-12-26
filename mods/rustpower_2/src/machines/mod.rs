//! RustPower 2 machines modules.
pub mod manager;
pub mod regulator;
pub mod relay;
pub mod retriever;
pub mod sorter;
pub mod sortron;
pub mod transposer;

use crate::machine::breaker::TubeBuffer;
use crate::machine::tube_flow;
use crate::ItemStack;
use std::collections::HashMap;

/// Takes what a machine has in hand out of its saved state, to drop when it is broken
/// (`TubeBuffer.onRemove`).
pub fn take_buffered(nbt: &mut HashMap<String, String>) -> Vec<ItemStack> {
    let one = nbt.remove("buffer").map(|v| serde_json::from_str(&v));
    let mut out = match one {
        Some(Ok(buffer)) => {
            let mut buffer: TubeBuffer = buffer;
            buffer.take_all_for_drop()
        }
        _ => Vec::new(),
    };
    if nbt.contains_key("buffers") {
        out.extend(sorter::TileSorter::from_nbt(nbt).take_all_for_drop());
        nbt.remove("buffers");
    }
    // And what is under way in a tube (`TubeFlow.onRemove`).
    if let Some(load) = nbt.get("tube").and_then(|v| tube_flow::Load::read(v)) {
        out.extend(load.contents.into_iter().map(|ti| ti.item));
        nbt.remove("tube");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_broken_machine_gives_up_its_items_once() {
        let mut sorter = sorter::TileSorter::default();
        sorter.buffer.add_new(ItemStack::new("minecraft:sand", 2));
        sorter.channel_buffers[5].add_new(ItemStack::new("minecraft:dirt", 3));
        let mut nbt = sorter.to_nbt();
        let mut buffer = TubeBuffer::default();
        buffer.add_new(ItemStack::new("minecraft:stone", 4));
        let text = serde_json::to_string(&buffer).expect("a buffer saves");
        nbt.insert("buffer".into(), text);
        let got: Vec<u32> = take_buffered(&mut nbt).iter().map(|s| s.count).collect();
        assert_eq!(got, [4, 2, 3]);
        assert!(take_buffered(&mut nbt).is_empty());
    }

    #[test]
    fn a_broken_tube_gives_up_what_is_inside_once() {
        use crate::machine::magtube::TubeItem;
        let mut load = tube_flow::Load::default();
        load.contents
            .push(TubeItem::new(2, ItemStack::new("minecraft:sand", 6)));
        let mut nbt = HashMap::from([("tube".to_string(), load.text())]);
        assert_eq!(take_buffered(&mut nbt)[0].count, 6);
        assert!(take_buffered(&mut nbt).is_empty());
    }
}
