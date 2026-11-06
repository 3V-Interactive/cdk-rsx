fn double_release<const B: usize, const P: usize>(allocation: Live<'_, '_, B, P>) {
    allocation.release();
    allocation.release();
}
