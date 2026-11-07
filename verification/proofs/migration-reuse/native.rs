pub fn native_cases() {
    for tag in [0u8, 17, 255] {
        let fields = [tag, tag.wrapping_add(1), tag.wrapping_add(17), tag.wrapping_add(91), 255];
        let a = joined::<1000>([11, 29, 57, 113, 239], fields, tag, [tag; 16]);
        assert!(a.reused && !a.changed_shape);
        let b = joined::<500>([11, 29, 57, 113, 239], fields, tag, [tag; 16]);
        assert!(b.reused && b.changed_shape);
    }
}
