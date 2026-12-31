pub fn top<T: PartialEq>(stacks: impl IntoIterator<Item = (T, u32)>) -> Vec<(T, u32)> {
    let mut merged: Vec<(T, u32)> = Vec::new();
    for (key, count) in stacks {
        match merged.iter_mut().find(|(seen, _)| *seen == key) {
            Some(entry) => entry.1 = entry.1.saturating_add(count),
            None => merged.push((key, count)),
        }
    }
    merged.sort_by_key(|entry| std::cmp::Reverse(entry.1));
    merged.truncate(8);
    merged
}
