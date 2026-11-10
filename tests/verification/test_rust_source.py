"""Lexical controls for exact source transport, independent of SDK pin hashes."""
import unittest

import rust_source as source


class SourceSelection(unittest.TestCase):
    def test_literals_and_nested_comments_do_not_close_the_item(self):
        item = '''  fn selected() {
    let a = "} // {"; let b = b'\\x7d'; let c = '\\u{7b}';
    let d = r###"} "## /* { */"###;
    /* } /* { } */ { */ nested({ 1 });
}'''
        self.assertEqual(source.complete_item(item + '\nfn after() {}', '  fn selected'), item)

    def test_anchors_must_identify_code(self):
        for text in ('// fn selected() {}\nfn actual() {}',
                     'fn actual() { let text = "fn selected() {}"; }'):
            with self.subTest(text=text), self.assertRaisesRegex(RuntimeError, 'not in code'):
                source.complete_item(text, 'fn selected()')

    def test_nested_generic_signature_and_effectful_body_stay_complete(self):
        item = 'fn selected<T: Fn() -> Array<{ 3 }>, const N: usize = { 2 }>(x: [u8; { 4 }]) { mutate(); }'
        self.assertEqual(source.complete_item(item + '\nfn after() {}', 'fn selected'), item)

    def test_explicit_closure_block_contract_is_retained(self):
        text = 'self.directory(|d| { let text = "}"; update(d); })?; outside();'
        self.assertEqual(source.complete_item(text, 'self.directory(|d| {'),
                         'self.directory(|d| { let text = "}"; update(d); }')

    def test_attributes_and_requested_indentation_are_not_reformatted(self):
        item = '    #[derive(Default)]\n    struct Selected { field: Option<[u8; 4]> }'
        self.assertEqual(source.complete_item(item + '\nstruct Other {}', '    #[derive(Default)]'), item)

    def test_duplicate_missing_or_bodyless_anchors_are_rejected(self):
        for text, anchor in [('fn a() {} fn a() {}', 'fn a()'),
                             ('fn a() {}', 'fn absent()'), ('fn a(); fn b() {}', 'fn a()')]:
            with self.subTest(text=text), self.assertRaises(RuntimeError):
                source.complete_item(text, anchor)

    def test_truncated_lexical_forms_and_unbalanced_body_are_rejected(self):
        for text in ('fn a() {', 'fn a() { "unterminated',
                     'fn a() { /* unterminated', 'fn a() { r##"bad"# }',
                     'fn a() { wrong(] }'):
            with self.subTest(text=text), self.assertRaises(RuntimeError):
                source.complete_item(text, 'fn a()')

    def test_obligation_lexer_keeps_its_narrow_literal_admission(self):
        with self.assertRaisesRegex(RuntimeError, 'raw string needs lexer review'):
            source.tokens('r#"not currently admitted in obligations"#')
        tokens = source.tokens('/* discarded */ assert!(x == "{ }");')
        self.assertEqual(tokens[0], source.Token('assert', 16))
        self.assertIn('"{ }"', [token.text for token in tokens])


if __name__ == '__main__':
    unittest.main()
