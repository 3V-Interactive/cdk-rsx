"""Reviewed declarations for verification-only standard-library trust leaves."""
import re

COPY_FILL = '''extern_spec! {
    impl<T: Copy> [T] {
        #[ensures((^self)@.len() == self@.len())]
        #[ensures(forall<i> 0 <= i && i < self@.len() ==> (^self)@[i] == value)]
        fn fill(&mut self, value: T);
    }
}'''


def audit_copy_fill(source):
    """Admit exactly the reviewed import and external declaration, plus comments."""
    code = re.sub(r'//[^\n]*', '', source)
    expected = 'use creusot_std::prelude::*;\n' + COPY_FILL
    if re.sub(r'\s+', '', code) != re.sub(r'\s+', '', expected):
        raise RuntimeError('Unreviewed standard-library Copy slice-fill module')
