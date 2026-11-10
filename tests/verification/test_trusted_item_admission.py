"""Complete narrow TCB pins reject changes before every trusted attribute."""
import unittest

import buddy_owner
import resize_entry
import slab_embedding
import trusted_items


class TrustedItemAdmission(unittest.TestCase):
    def cases(self):
        return (
            (buddy_owner, lambda proof: buddy_owner.audit(proof,buddy_owner.FIXTURE.read_text())),
            (slab_embedding, lambda proof: slab_embedding.audit(proof,slab_embedding.FIXTURE.read_text())),
            (resize_entry, lambda proof: resize_entry.audit(resize_entry.SDK.read_text(),proof)),
        )

    def test_every_declared_tcb_item_is_fully_pinned_with_attached_attributes(self):
        for module,audit in self.cases():
            proof=module.PROOF.read_text();audit(proof)
            self.assertEqual(trusted_items.trusted_functions(proof),list(module.TRUST_PINS))
            for name in module.TRUST_PINS:
                item=trusted_items.decorated_function(proof,name)
                for prefix in ('#[ensures(false)]\n',
                               '#[creusot_std :: prelude :: ensures(false)]\n /* attached */\n',
                               '#[ensures(false)]\n // comment between attributes\n'):
                    with self.subTest(component=module.__name__,name=name,prefix=prefix),self.assertRaises(RuntimeError):
                        audit(proof.replace(item,prefix+item,1))
                # Inserting above trusted also covers logic attributes already
                # attached above it (the two opaque Layout observations).
                changed=item.replace('#[trusted]','#[ensures(false)]\n#[trusted]',1)
                with self.subTest(component=module.__name__,name=name),self.assertRaises(RuntimeError):
                    audit(proof.replace(item,changed,1))

    def test_extra_qualified_trust_and_changed_qualified_leaf_are_refused(self):
        for module,audit in self.cases():
            proof=module.PROOF.read_text()
            for attribute in ('#[creusot_std::prelude::trusted]',
                              '# [ creusot_std /* path */ :: prelude :: trusted ]',
                              '#[::creusot_std::prelude::trusted]',
                              '#[cfg_attr(all(), creusot_std::prelude::trusted)]'):
                with self.subTest(component=module.__name__,attribute=attribute),self.assertRaises(RuntimeError):
                    audit(proof+'\n'+attribute+'\nunsafe fn unreviewed_leaf() {}\n')
            changed=proof.replace('#[trusted]','#[creusot_std::prelude::trusted]',1)
            with self.subTest(component=module.__name__),self.assertRaises(RuntimeError):audit(changed)
            audit(proof+'\n// #[creusot_std::prelude::trusted] fn comment_only() {}\n')

    def test_unsupported_or_ambiguous_function_forms_fail_closed(self):
        for source in ('#[trusted] extern "C" fn leaf() {}',
                       '#[trusted] pub(crate) fn leaf() {}',
                       '#[trusted] fn leaf();',
                       '#[trusted] fn leaf() {} fn leaf() {}'):
            with self.subTest(source=source),self.assertRaises(RuntimeError):
                trusted_items.decorated_function(source,'leaf')


if __name__=='__main__':unittest.main()
