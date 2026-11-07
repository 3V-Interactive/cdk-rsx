fn moved_building() {
    let mut building = Building::<u8>::new(1);
    building.push(7);
    let owner = building.finish();
    let duplicate = building.finish();
    drop((owner, duplicate));
}
