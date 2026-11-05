"""Reviewed declarations for verification-only standard-library trust leaves."""

COPY_FILL = '''extern_spec! {
    impl<T: Copy> [T] {
        #[ensures((^self)@.len() == self@.len())]
        #[ensures(forall<i> 0 <= i && i < self@.len() ==> (^self)@[i] == value)]
        fn fill(&mut self, value: T);
    }
}'''
