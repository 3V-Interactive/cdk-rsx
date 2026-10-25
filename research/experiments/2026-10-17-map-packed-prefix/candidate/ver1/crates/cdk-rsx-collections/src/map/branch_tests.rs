use super::*;

const PROFILES: [(Option<usize>, usize); 5] = [
    (Some(2), 129),
    (Some(8), 129),
    (Some(13), 126),
    (Some(512), 8),
    (None, 33),
];

fn child(serial: usize) -> NodeId {
    NodeId(BlockId {
        offset: ((serial as u64 + 1) * 64) | (serial as u64 % 3 + 1),
        incarnation: serial as u64 + 7,
    })
}

fn key(width: Option<usize>, serial: usize) -> Vec<u8> {
    let len = width.unwrap_or([0, 1, 8, 32, 33, 127, 512][serial % 7]);
    (0..len)
        .map(|byte| (serial.rotate_right((byte % 8) as u32) as u8).wrapping_add(byte as u8))
        .collect()
}

fn encoded(bytes: &[u8]) -> EncodedBytes {
    EncodedBytes::from_slice(bytes)
}

fn check(branch: &Branch, keys: &[Vec<u8>], children: &[NodeId]) -> Result<()> {
    assert_eq!(branch.count(), keys.len());
    assert_eq!(branch.children()?, children);
    for (index, key) in keys.iter().enumerate() {
        assert_eq!(branch.key(index).as_slice(), key);
    }
    // Independent serialization also checks child tags and length framing.
    let mut bytes = vec![0; HEADER];
    bytes[..4].copy_from_slice(&MAGIC.to_le_bytes());
    bytes[4] = 1;
    bytes[5..7].copy_from_slice(&(keys.len() as u16).to_le_bytes());
    for (index, child) in children.iter().enumerate() {
        if index != 0 {
            bytes.extend_from_slice(&(keys[index - 1].len() as u16).to_le_bytes());
            bytes.extend_from_slice(&keys[index - 1]);
        }
        bytes.extend_from_slice(&child.0.offset.to_le_bytes());
        bytes.extend_from_slice(&child.0.incarnation.to_le_bytes());
        assert_eq!(branch.child(index)?, *child);
    }
    let len = bytes.len() as u32;
    bytes[24..28].copy_from_slice(&len.to_le_bytes());
    branch.with_bytes(|actual| {
        assert_eq!(actual, bytes);
        Ok(())
    })
}

#[test]
fn branch_edits_match_separate_key_and_child_vectors() -> Result<()> {
    for (width, count) in PROFILES {
        let mut branch = Branch::new(width, child(0));
        let mut keys = Vec::new();
        let mut children = vec![child(0)];
        check(&branch, &keys, &children)?;
        for serial in 0..count {
            let index = [0, keys.len() / 2, keys.len()][serial % 3];
            let bytes = key(width, serial);
            branch.insert(index, encoded(&bytes), child(serial + 1));
            keys.insert(index, bytes);
            children.insert(index + 1, child(serial + 1));
            check(&branch, &keys, &children)?;
        }
        for index in (0..keys.len()).step_by(3) {
            let replacement = key(width, index + 1_000);
            let old = branch.replace_key(index, encoded(&replacement));
            assert_eq!(old.as_slice(), keys[index]);
            keys[index] = replacement;
            check(&branch, &keys, &children)?;
        }
        let before = branch.with_bytes(|bytes| Ok(bytes.to_vec()))?;
        let first = key(width, 2_000);
        branch.prepend(child(900), encoded(&first));
        keys.insert(0, first);
        children.insert(0, child(900));
        check(&branch, &keys, &children)?;
        let (left, separator) = branch.pop_front();
        assert_eq!(left, children.remove(0));
        assert_eq!(separator.as_slice(), keys.remove(0));
        branch.with_bytes(|bytes| {
            assert_eq!(bytes, before);
            Ok(())
        })?;
        for turn in 0..3 {
            let index = [0, keys.len() / 2, keys.len() - 1][turn];
            let (separator, right) = branch.remove(index);
            assert_eq!(separator.as_slice(), keys.remove(index));
            assert_eq!(right, children.remove(index + 1));
            check(&branch, &keys, &children)?;
        }
        while !keys.is_empty() {
            if keys.len() % 2 == 0 {
                let (left, separator) = branch.pop_front();
                assert_eq!(left, children.remove(0));
                assert_eq!(separator.as_slice(), keys.remove(0));
            } else {
                let (separator, right) = branch.pop_back();
                assert_eq!(separator.as_slice(), keys.pop().unwrap());
                assert_eq!(right, children.pop().unwrap());
            }
            check(&branch, &keys, &children)?;
        }
    }
    Ok(())
}

#[test]
fn every_split_midpoint_and_append_preserve_exact_branch_bytes() -> Result<()> {
    for (width, capacity) in PROFILES {
        for count in 1..=capacity {
            let keys: Vec<_> = (0..count).map(|serial| key(width, serial)).collect();
            let children: Vec<_> = (0..=count).map(child).collect();
            let mut branch = Branch::new(width, children[0]);
            for (index, key) in keys.iter().enumerate() {
                branch.insert(index, encoded(key), children[index + 1]);
            }
            let before = branch.with_bytes(|bytes| Ok(bytes.to_vec()))?;
            let (separator, right) = branch.split();
            let mid = count / 2;
            assert_eq!(separator.as_slice(), keys[mid]);
            check(&branch, &keys[..mid], &children[..=mid])?;
            check(&right, &keys[mid + 1..], &children[mid + 1..])?;
            branch.append(separator, right);
            check(&branch, &keys, &children)?;
            branch.with_bytes(|bytes| {
                assert_eq!(bytes, before);
                Ok(())
            })?;
        }
    }
    Ok(())
}
