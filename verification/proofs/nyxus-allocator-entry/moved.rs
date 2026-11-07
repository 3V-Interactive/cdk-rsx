fn duplicate_empty() {
    let layout = Layout::from_size_align(0, 1).unwrap();
    let owner = Empty::construct_empty(layout, false);
    let once = owner.resize_empty(layout, false);
    let twice = owner.resize_empty(layout, true);
    drop((once, twice));
}
