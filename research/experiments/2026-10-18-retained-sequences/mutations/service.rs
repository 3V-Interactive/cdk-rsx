
impl<A: MutAccess> BenchView<'_, A>
where
    A::Reader: Sized,
    A::Writer: Sized,
{
    pub fn hash_mutation(&self, operation: u8, keys: &[u64]) -> Result<(u64, u64)> {
        self.memory.hashes()?.with_writer(0, |map| {
            let start = cdk_rsx::api::instruction_counter();
            let mut count = 0;
            match operation {
                0 => { count = map.len() as u64; map.clear(); }
                1 | 2 => for key in keys {
                    count += u64::from(map.remove(key)?.is_some());
                    if operation == 2 { map.insert(*key, value(*key))?; }
                },
                _ => return Err(Error::InvalidInput("hash mutation diagnostic")),
            }
            Ok((cdk_rsx::api::instruction_counter() - start, count))
        })
    }
}
