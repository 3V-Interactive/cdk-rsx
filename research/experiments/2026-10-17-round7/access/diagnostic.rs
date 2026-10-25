// Measurement-only overlay. Do not include this module in production changes.
#[cfg(test)]
mod read_admission_layout_diagnostic {
    use super::*;
    use crate::VecMemory;

    #[test]
    #[ignore = "measurement-only overlay; run explicitly, then reverse its patch"]
    fn print_read_admission_layout_sizes() {
        macro_rules! report {
            ($ty:ty) => {
                println!(
                    "{} = {} bytes",
                    stringify!($ty),
                    core::mem::size_of::<$ty>()
                );
            };
        }
        report!(ResourceId);
        report!(ResourceMeta);
        report!(Descriptor);
        report!(ReadDescriptor);
        report!(Option<(ResourceId, Descriptor)>);
        report!(Option<(ResourceId, ReadDescriptor)>);
        report!(InlineCache<ResourceId, Descriptor>);
        report!(InlineCache<ResourceId, ReadDescriptor>);
        report!(ReadCache);
        report!(Read<'static, VecMemory>);
    }
}
