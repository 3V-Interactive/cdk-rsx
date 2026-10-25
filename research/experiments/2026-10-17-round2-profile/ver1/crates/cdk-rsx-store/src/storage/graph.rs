//! Persistent retaining edges and exact cycle checks.
use super::*;

impl<M: Memory> Write<'_, M> {
    fn write_edge(&mut self, resource: ResourceId, id: BlockId, edge: &Edge) -> Result<()> {
        self.store.block(resource, id)?;
        let mut bytes = [0; EDGE_BYTES as usize];
        put64(&mut bytes, 0, edge.target.slot);
        put64(&mut bytes, 8, edge.target.serial);
        put64(&mut bytes, 16, edge.count);
        put_id(&mut bytes, 24, edge.reverse_prev);
        put_id(&mut bytes, 40, edge.reverse_next);
        self.write(id.offset + BLOCK_HEADER, &bytes)
    }
    pub(super) fn branch(
        &self,
        resource: ResourceId,
        id: BlockId,
    ) -> Result<(u64, BlockId, BlockId)> {
        if self.store.block(resource, id)?.len != 48 {
            return Err(Error::Corrupt("retention branch"));
        }
        let mut b = [0; 48];
        self.store.memory.read(id.offset + BLOCK_HEADER, &mut b)?;
        let bit = get64(&b, 0);
        if bit > 63 {
            return Err(Error::Corrupt("retention bit"));
        }
        Ok((
            bit,
            id_at(&b, 8).ok_or(Error::Corrupt("retention left"))?,
            id_at(&b, 24).ok_or(Error::Corrupt("retention right"))?,
        ))
    }
    fn write_branch(&mut self, id: BlockId, bit: u64, left: BlockId, right: BlockId) -> Result<()> {
        let mut b = [0; 48];
        put64(&mut b, 0, bit);
        put_id(&mut b, 8, Some(left));
        put_id(&mut b, 24, Some(right));
        self.write(id.offset + BLOCK_HEADER, &b)
    }
    pub(super) fn edge_path(&self, from: ResourceId, target: u64) -> Result<Vec<(BlockId, bool)>> {
        let d = self.store.descriptor(from, self.owner, true)?;
        let mut path = Vec::new();
        let mut current = d.edges;
        while let Some(id) = current {
            if path.len() > 64 {
                return Err(Error::Corrupt("retention depth"));
            }
            match self.store.block(from, id)?.len {
                EDGE_BYTES => {
                    path.push((id, false));
                    break;
                }
                48 => {
                    let (bit, left, right) = self.branch(from, id)?;
                    let choose_right = (target >> bit) & 1 != 0;
                    path.push((id, choose_right));
                    current = Some(if choose_right { right } else { left });
                }
                _ => return Err(Error::Corrupt("retention node")),
            }
        }
        Ok(path)
    }
    fn change_edge_child(
        &mut self,
        from: ResourceId,
        parent: Option<(BlockId, bool)>,
        child: Option<BlockId>,
    ) -> Result<()> {
        if let Some((id, right)) = parent {
            let (bit, left, old_right) = self.branch(from, id)?;
            let child = child.ok_or(Error::Corrupt("missing retention child"))?;
            self.write_branch(
                id,
                bit,
                if right { left } else { child },
                if right { child } else { old_right },
            )
        } else {
            let mut d = self.store.descriptor(from, self.owner, true)?;
            d.edges = child;
            self.save_descriptor(from, &d)
        }
    }
    /// Incoming links are stored in the source's outgoing leaf. Resolve that
    /// source before checking placement: reverse links can cross storage arenas.
    fn incoming_edge(&self, target: ResourceId, id: BlockId) -> Result<(ResourceId, Edge)> {
        let block = self.store.raw_block(id.offset)?;
        let source = block.resource;
        // Retired ancestors still retain their children until reclamation has
        // removed the edge; excluding them would hide an actual cycle.
        let descriptor = self.store.descriptor(source, self.owner, true)?;
        if block.incarnation != id.incarnation
            || descriptor.storage != Storage::of_address(id.offset)
        {
            return Err(Error::StaleHandle);
        }
        if block.len != EDGE_BYTES {
            return Err(Error::Corrupt("edge allocation"));
        }
        // No mutation intervenes: reuse the checked block and descriptor rather
        // than repeating the allocator ancestry reads for this same leaf.
        let edge = self.store.read_edge_payload(id)?;
        if source == target || edge.target != target {
            return Err(Error::Corrupt("incoming retention target"));
        }
        Ok((source, edge))
    }

    /// Check the local list neighborhood before changing an existing leaf. This
    /// also rejects stale incarnations and wrong-owner pointers in either arena.
    fn validate_incoming(&self, target: &Descriptor, id: BlockId, edge: &Edge) -> Result<()> {
        if target.inbound < edge.count || target.incoming.is_none() {
            return Err(Error::Corrupt("incoming retention count"));
        }
        if let Some(previous) = edge.reverse_prev {
            if previous == id || target.incoming == Some(id) {
                return Err(Error::Corrupt("incoming retention previous"));
            }
            let (_, previous) = self.incoming_edge(edge.target, previous)?;
            if previous.reverse_next != Some(id) {
                return Err(Error::Corrupt("incoming retention previous"));
            }
        } else if target.incoming != Some(id) {
            return Err(Error::Corrupt("incoming retention head"));
        }
        if let Some(next) = edge.reverse_next {
            if next == id || Some(next) == edge.reverse_prev {
                return Err(Error::Corrupt("incoming retention next"));
            }
            let (_, next) = self.incoming_edge(edge.target, next)?;
            if next.reverse_prev != Some(id) {
                return Err(Error::Corrupt("incoming retention next"));
            }
        }
        Ok(())
    }

    fn check_cycle(&self, from: ResourceId, to: ResourceId) -> Result<()> {
        // A new from -> to edge creates a cycle exactly when to is already an
        // ancestor of from. Search those ancestors, never the attached child's
        // descendants. Attaching a large populated child to a shallow parent
        // therefore costs the same as attaching an empty child.
        let mut queue = VecDeque::from([from]);
        let mut seen = BTreeSet::new();
        let mut work = 0;
        while let Some(resource) = queue.pop_front() {
            if resource == to {
                return Err(Error::InvalidInput("retention cycle"));
            }
            if !seen.insert(resource) {
                continue;
            }
            if seen.len() > MAX_GRAPH_NODES {
                return Err(Error::BudgetExceeded);
            }
            let d = self.store.descriptor(resource, self.owner, true)?;
            let mut incoming = d.incoming;
            let mut previous = None;
            let mut total = 0u64;
            while let Some(node) = incoming {
                work += 1;
                if work > MAX_GRAPH_EDGES {
                    return Err(Error::BudgetExceeded);
                }
                let (source, edge) = self.incoming_edge(resource, node)?;
                if edge.reverse_prev != previous || edge.reverse_next == Some(node) {
                    return Err(Error::Corrupt("incoming retention links"));
                }
                total = total.checked_add(edge.count).ok_or(Error::Overflow)?;
                queue.push_back(source);
                previous = Some(node);
                incoming = edge.reverse_next;
            }
            if total != d.inbound {
                return Err(Error::Corrupt("incoming retention count"));
            }
        }
        Ok(())
    }
    pub(super) fn retain_resource(&mut self, from: ResourceId, to: ResourceId) -> Result<()> {
        let _profile_span = Span::enter(Phase::StoreReferences);
        let source = self.store.descriptor(from, self.owner, false)?;
        let target = self.store.descriptor(to, self.owner, false)?;
        if from == to {
            return Err(Error::InvalidInput("retention cycle"));
        }
        if let Some(depth) = source.reference_depth
            && target.reference_depth.is_none_or(|target| target >= depth)
        {
            return Err(Error::InvalidInput("retention depth"));
        }
        let path = self.edge_path(from, to.serial)?;
        if let Some((leaf, _)) = path.last() {
            let mut edge = self.store.read_edge(from, *leaf)?;
            if edge.target == to {
                self.validate_incoming(&target, *leaf, &edge)?;
                edge.count = edge.count.checked_add(1).ok_or(Error::Overflow)?;
                let mut target = target;
                target.inbound = target.inbound.checked_add(1).ok_or(Error::Overflow)?;
                self.write_edge(from, *leaf, &edge)?;
                let mut source = self.store.descriptor(from, self.owner, false)?;
                source.meta.revision =
                    source.meta.revision.checked_add(1).ok_or(Error::Overflow)?;
                self.save_descriptor(from, &source)?;
                target.meta.revision =
                    target.meta.revision.checked_add(1).ok_or(Error::Overflow)?;
                return self.save_descriptor(to, &target);
            }
        }
        // Any existing path back to `from` requires an incoming edge. A detached
        // root (including a module catalog) can attach a large graph in bounded
        // work without traversing that graph merely to prove this fact.
        if (source.inbound == 0) != source.incoming.is_none() {
            return Err(Error::Corrupt("incoming retention head"));
        }
        if (target.edge_count == 0) != target.edges.is_none() {
            return Err(Error::Corrupt("outgoing retention root"));
        }
        // A leaf target cannot reach the source either. This also keeps normal
        // construction cheap under parents with many shared ancestors.
        // Ranked layouts prove acyclicity by strict descent. Their descendants
        // are all ranked too, so a ranked target cannot reach an unranked source.
        // Only edges wholly within unrestricted plugin graphs need traversal.
        if source.reference_depth.is_none()
            && target.reference_depth.is_none()
            && source.inbound != 0
            && target.edge_count != 0
        {
            self.check_cycle(from, to)?;
        }
        let leaf = self.allocate(from, EDGE_BYTES)?;
        // Fetch after allocation, because it can update descriptor allocation
        // links. Never write an old descriptor over those updates.
        let mut target = self.store.descriptor(to, self.owner, false)?;
        if (target.inbound == 0) != target.incoming.is_none() {
            return Err(Error::Corrupt("incoming retention head"));
        }
        if let Some(head) = target.incoming {
            let (source, mut old) = self.incoming_edge(to, head)?;
            if old.reverse_prev.is_some() {
                return Err(Error::Corrupt("incoming retention head"));
            }
            old.reverse_prev = Some(leaf);
            self.write_edge(source, head, &old)?;
        }
        self.write_edge(
            from,
            leaf,
            &Edge {
                target: to,
                count: 1,
                reverse_prev: None,
                reverse_next: target.incoming,
            },
        )?;
        if let Some((old_leaf, _)) = path.last() {
            let old = self.store.read_edge(from, *old_leaf)?;
            let different = old.target.serial ^ to.serial;
            if different == 0 {
                return Err(Error::Corrupt("resource serial uniqueness"));
            }
            let bit = 63 - u64::from(different.leading_zeros());
            let mut parent = None;
            let mut subtree = self
                .store
                .descriptor(from, self.owner, false)?
                .edges
                .unwrap();
            for &(node, right) in path.iter().take(path.len() - 1) {
                let (node_bit, left, old_right) = self.branch(from, node)?;
                if node_bit < bit {
                    break;
                }
                parent = Some((node, right));
                subtree = if right { old_right } else { left };
            }
            let branch = self.allocate(from, 48)?;
            let right = (to.serial >> bit) & 1 != 0;
            self.write_branch(
                branch,
                bit,
                if right { subtree } else { leaf },
                if right { leaf } else { subtree },
            )?;
            self.change_edge_child(from, parent, Some(branch))?;
        } else {
            self.change_edge_child(from, None, Some(leaf))?;
        }
        let mut d = self.store.descriptor(from, self.owner, false)?;
        d.edge_count = d.edge_count.checked_add(1).ok_or(Error::Overflow)?;
        d.meta.revision = d.meta.revision.checked_add(1).ok_or(Error::Overflow)?;
        self.save_descriptor(from, &d)?;
        target.incoming = Some(leaf);
        target.inbound = target.inbound.checked_add(1).ok_or(Error::Overflow)?;
        target.meta.revision = target.meta.revision.checked_add(1).ok_or(Error::Overflow)?;
        self.save_descriptor(to, &target)
    }
    pub(super) fn remove_edge(
        &mut self,
        from: ResourceId,
        to: ResourceId,
        all: bool,
        retired: bool,
    ) -> Result<()> {
        let _profile_span = Span::enter(Phase::StoreReferences);
        self.store.descriptor(from, self.owner, retired)?;
        let mut target = self.store.descriptor(to, self.owner, false)?;
        let path = self.edge_path(from, to.serial)?;
        let leaf = path.last().ok_or(Error::NotFound)?.0;
        let mut edge = self.store.read_edge(from, leaf)?;
        if edge.target != to {
            return Err(Error::NotFound);
        }
        self.validate_incoming(&target, leaf, &edge)?;
        let count = if all { edge.count } else { 1 };
        target.inbound = target
            .inbound
            .checked_sub(count)
            .ok_or(Error::Corrupt("inbound retention"))?;
        if count < edge.count {
            edge.count -= count;
            self.write_edge(from, leaf, &edge)?;
        } else {
            // Unlink once per distinct source -> target pair, not once per
            // counted reference. Both neighbors can be in another arena.
            if let Some(previous) = edge.reverse_prev {
                let (source, mut previous_edge) = self.incoming_edge(to, previous)?;
                previous_edge.reverse_next = edge.reverse_next;
                self.write_edge(source, previous, &previous_edge)?;
            } else {
                target.incoming = edge.reverse_next;
            }
            if let Some(next) = edge.reverse_next {
                let (source, mut next_edge) = self.incoming_edge(to, next)?;
                next_edge.reverse_prev = edge.reverse_prev;
                self.write_edge(source, next, &next_edge)?;
            }
            if path.len() == 1 {
                self.change_edge_child(from, None, None)?;
            } else {
                let (parent, right) = path[path.len() - 2];
                let (_, left, old_right) = self.branch(from, parent)?;
                let sibling = if right { left } else { old_right };
                let grandparent = if path.len() > 2 {
                    Some(path[path.len() - 3])
                } else {
                    None
                };
                self.change_edge_child(from, grandparent, Some(sibling))?;
                self.free_member(from, parent, retired)?;
            }
            self.free_member(from, leaf, retired)?;
            let mut d = self.store.descriptor(from, self.owner, retired)?;
            d.edge_count = d
                .edge_count
                .checked_sub(1)
                .ok_or(Error::Corrupt("edge count"))?;
            self.save_descriptor(from, &d)?;
        }
        let mut source = self.store.descriptor(from, self.owner, retired)?;
        source.meta.revision = source.meta.revision.checked_add(1).ok_or(Error::Overflow)?;
        self.save_descriptor(from, &source)?;
        target.meta.revision = target.meta.revision.checked_add(1).ok_or(Error::Overflow)?;
        self.save_descriptor(to, &target)?;
        if target.inbound == 0 && target.disposal {
            self.defer_disposal(to)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{HybridMemory, VecMemory};

    const OWNER: OwnerId = OwnerId(619);

    fn fixture() -> (
        Store<HybridMemory<VecMemory, VecMemory>>,
        ResourceId,
        ResourceId,
        ResourceId,
    ) {
        let mut store =
            Store::format(HybridMemory::new(VecMemory::new(), VecMemory::new())).unwrap();
        let (a, b, c) = store
            .write(OWNER, |tx| {
                let a = tx.create(619, 1)?;
                let b = tx.with_storage(Storage::Stable, |tx| tx.create(619, 1))?;
                let c = tx.create(619, 1)?;
                tx.retain(a, b)?;
                tx.retain(b, c)?;
                Ok((a, b, c))
            })
            .unwrap();
        (store, a, b, c)
    }

    #[test]
    fn reverse_pointer_stale_incarnation_is_rejected() {
        let (mut store, a, b, _) = fixture();
        store
            .write(OWNER, |tx| {
                let mut descriptor = tx.store.descriptor(b, OWNER, false)?;
                descriptor.incoming.as_mut().unwrap().incarnation += 1;
                tx.save_descriptor(b, &descriptor)
            })
            .unwrap();
        assert_eq!(
            crate::test_host::write(&mut store, OWNER, |tx| tx.retain(b, a)),
            Err(Error::StaleHandle)
        );
    }

    #[test]
    fn reverse_pointer_wrong_target_is_rejected() {
        let (mut store, a, b, c) = fixture();
        store
            .write(OWNER, |tx| {
                let mut descriptor = tx.store.descriptor(c, OWNER, false)?;
                descriptor.incoming = Some(tx.edge_path(a, b.serial)?.last().unwrap().0);
                tx.save_descriptor(c, &descriptor)
            })
            .unwrap();
        assert_eq!(
            crate::test_host::write(&mut store, OWNER, |tx| tx.retain(c, a)),
            Err(Error::Corrupt("incoming retention target"))
        );
    }

    #[test]
    fn reverse_pointer_foreign_owner_is_rejected() {
        let (mut store, a, b, _) = fixture();
        let foreign = OwnerId(620);
        let pointer = store
            .write(foreign, |tx| {
                let a = tx.create(619, 1)?;
                let b = tx.create(619, 1)?;
                tx.retain(a, b)?;
                Ok(tx.edge_path(a, b.serial)?.last().unwrap().0)
            })
            .unwrap();
        store
            .write(OWNER, |tx| {
                let mut descriptor = tx.store.descriptor(b, OWNER, false)?;
                descriptor.incoming = Some(pointer);
                tx.save_descriptor(b, &descriptor)
            })
            .unwrap();
        assert_eq!(
            crate::test_host::write(&mut store, OWNER, |tx| tx.retain(b, a)),
            Err(Error::WrongOwner)
        );
    }

    #[test]
    fn broken_reverse_neighbors_prevent_unlink() {
        let (mut store, a, b, _) = fixture();
        let other = store
            .write(OWNER, |tx| {
                let other = tx.with_storage(Storage::Stable, |tx| tx.create(619, 1))?;
                tx.retain(other, b)?;
                let leaf = tx.edge_path(other, b.serial)?.last().unwrap().0;
                let mut edge = tx.store.read_edge(other, leaf)?;
                edge.reverse_next = Some(leaf);
                tx.write_edge(other, leaf, &edge)?;
                Ok(other)
            })
            .unwrap();
        assert_eq!(
            crate::test_host::write(&mut store, OWNER, |tx| tx.release(other, b)),
            Err(Error::Corrupt("incoming retention next"))
        );
        assert_eq!(
            crate::test_host::write(&mut store, OWNER, |tx| tx.release(a, b)),
            Err(Error::Corrupt("incoming retention previous"))
        );
    }
}
