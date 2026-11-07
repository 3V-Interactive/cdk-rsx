fn coalesce(tail:bool)->(u32,u32,u32) {
    let b=kani::any::<u32>()&COUNTER_MAX;let c=valid_counter();let a=kani::any::<u32>()&COUNTER_MAX;
    let p=valid_counter();let r=valid_counter();let free=(kani::any::<u32>()&COUNTER_MAX).min(COUNTER_MAX-1);let origin=kani::any();
    let mut graph=fixture(tail,b,c,a,p,r,free,origin);
    let outer=graph.rows[3];let right=graph.rows[4];let old_after=graph.rows[2];let old_free=graph.rows[5];let exterior=graph.rows[6];
    let released=token(4160,7680,c);let left_token=token(4288,6656,p);
    assert!(matches!(Graph::validate_slab(released,&graph.rows[1],512,9216),Ok(4)),"SOURCE_TOKEN_ADMITTED_BEFORE_RELEASE");
    let mut pending=graph.rows[1];pending.live-=1;
    graph.release_slab(4160,pending);
    let b_next=if b<COUNTER_MAX {4416}else{0};
    let after_b=if b<COUNTER_MAX {4096}else{4416};
    let a_next=if a<COUNTER_MAX {after_b}else{0};
    let after_a=if !tail && a<COUNTER_MAX {4224}else{after_b};
    assert!(inactive(&graph.rows[0],b,b_next),"BEFORE_DESCRIPTOR_RETIRES_WITH_EXACT_COUNTER_AND_FREE_LINK");
    if !tail {assert!(inactive(&graph.rows[2],a,a_next),"AFTER_DESCRIPTOR_RETIRES_WITH_EXACT_COUNTER_AND_FREE_LINK");}
    assert!(same(&graph.rows[5],&old_free),"EXISTING_DESCRIPTOR_FREE_TAIL_FRAME");
    assert!(same(&graph.rows[6],&exterior),"UNRELATED_FREE_EXTENT_METADATA_FRAME");
    let allocator=graph.allocator.get_mut().as_ref().unwrap();
    assert!(allocator.descriptor_cursor==4544 && allocator.descriptor_limit==4608,"DESCRIPTOR_ISLAND_CURSOR_FRAME");
    assert!(allocator.dirty_common && allocator.dirty_bins==0,"COMMON_AND_PARTIAL_BIN_DIRTY_STATE");
    let q=(kani::any::<u8>()%53) as usize;
    assert!(allocator.bins[q]==0,"ALL_PARTIAL_BIN_HEADS_FRAME");
    let q=(kani::any::<u8>()&63) as usize;
    assert!(allocator.frees[q]==if q==11 {4480}else if !tail && q==10 {4160}else{0},"COMPLETE_FREE_BIN_HEAD_RELATION");
    let head=allocator.frees[q];
    assert!(((allocator.free_mask>>q)&1!=0)==(head!=0),"EVERY_FREE_MASK_BIT_MATCHES_ITS_HEAD");
    if head!=0 {
        let free=&graph.rows[descriptor_index(head)];
        assert!(free.first==0 && free.base!=0 && free.prev==0 && Graph::free_bin(free.span)==q,"EVERY_FREE_HEAD_NAMES_ITS_CANONICAL_BIN");
    }
    assert!(allocator.free_mask==if tail {1<<11}else{(1<<10)|(1<<11)},"EXACT_FREE_MASK_AFTER_SHARED_BIN_REMOVAL");
    assert!(allocator.dirty_frees==if tail {1<<9}else{(1<<9)|(1<<10)},"EXACT_TOUCHED_FREE_BINS");
    if tail {
        let next=if c<COUNTER_MAX {after_a}else{0};let head=if c<COUNTER_MAX {4160}else{after_a};
        assert!(inactive(&graph.rows[1],c,next) && allocator.descriptor_free==head,"TAIL_DESCRIPTOR_RETIRES_WITH_EXACT_STACK");
        assert!(allocator.end==7168 && allocator.tail==4288,"TAIL_RETREATS_TO_PRESERVED_PREDECESSOR");
        assert!(graph.rows[3].after==0 && same(&graph.rows[4],&right) && same(&graph.rows[2],&old_after),"TAIL_REPAIRS_END_EDGE_AND_FRAMES_EXHAUSTED_EXTERIOR");
    } else {
        let merged=&graph.rows[1];
        assert!(merged.base==7168 && merged.span==1536 && merged.before==4288 && merged.after==4352,"BOTH_NEIGHBORS_FORM_EXACT_COALESCED_INTERVAL");
        assert!(merged.prev==0 && merged.next==0 && merged.first==0 && merged.counter==c && merged.class==4 && merged.live==0 && merged.cursor==0 && merged.free==0,"COALESCED_FREE_DESCRIPTOR_STATE");
        assert!(allocator.end==9216 && allocator.tail==4352 && allocator.descriptor_free==after_a,"NONTAIL_FRONTIER_AND_DESCRIPTOR_STACK");
        assert!(graph.rows[3].after==4160 && graph.rows[4].before==4160,"EXTENT_CHAIN_RELINKS_BOTH_NEIGHBORS");
        assert!(matches!(Graph::validate_slab(token(4352,8704,r),&graph.rows[4],512,9216),Ok(4)),"RIGHT_LIVE_TOKEN_REMAINS_ADMITTED");
        let mut expected_right=right;expected_right.before=4160;
        assert!(same(&graph.rows[4],&expected_right),"RIGHT_LIVE_ALLOCATION_METADATA_FRAME");
    }
    let mut expected_left=outer;expected_left.after=if tail {0}else{4160};
    assert!(same(&graph.rows[3],&expected_left),"LEFT_LIVE_ALLOCATION_METADATA_FRAME");
    assert!(matches!(Graph::validate_slab(left_token,&graph.rows[3],512,allocator.end),Ok(4)),"LEFT_LIVE_TOKEN_REMAINS_ADMITTED");
    assert!(Graph::validate_slab(released,&graph.rows[1],512,9216).is_err(),"RELEASED_TOKEN_CANONICAL_GUARD_REJECTS");
    assert!(graph.origin==origin && allocator.end>=4608,"NAMESPACE_AND_PROTECTED_ISLAND_BOUND");
    let i=(kani::any::<u8>()%7) as usize;let here=graph.rows[i];
    if here.base!=0 {
        assert!(here.span>0 && here.base>=4608 && here.base+here.span<=allocator.end,"EVERY_EXTENT_EXCLUDES_METADATA_AND_FITS_FRONTIER");
        if here.before!=0 {
            let before=graph.rows[descriptor_index(here.before)];
            assert!(before.after==4096+64*i as u64 && before.base+before.span==here.base,"COMPLETE_EXTENT_PREDECESSOR_RECIPROCITY");
        }
        if here.after!=0 {
            let after=graph.rows[descriptor_index(here.after)];
            assert!(after.before==4096+64*i as u64 && here.base+here.span==after.base,"COMPLETE_EXTENT_SUCCESSOR_RECIPROCITY");
        }
        let j=(kani::any::<u8>()%7) as usize;let other=graph.rows[j];
        if i!=j && other.base!=0 {
            assert!(here.base+here.span<=other.base || other.base+other.span<=here.base,"ALL_ACTIVE_EXTENTS_REMAIN_DISJOINT");
        }
    }
    (b,c,a)
}
#[kani::proof]
#[kani::unwind(16)]
fn complete_two_sided_release_and_rebin() {
    let (b,_,a)=coalesce(false);
    kani::cover!(b==COUNTER_MAX && a==COUNTER_MAX,"BOTH_NEIGHBOR_COUNTERS_EXHAUSTED");
    kani::cover!(b<COUNTER_MAX && a<COUNTER_MAX,"BOTH_NEIGHBOR_COUNTERS_REUSABLE");
}
#[kani::proof]
#[kani::unwind(16)]
fn release_left_free_neighbor_and_tail_retreat() {
    let (b,c,_)=coalesce(true);
    kani::cover!(b==COUNTER_MAX && c==COUNTER_MAX,"TAIL_RELEASED_COUNTERS_EXHAUSTED");
    kani::cover!(b<COUNTER_MAX && c<COUNTER_MAX,"TAIL_RELEASED_COUNTERS_REUSABLE");
}
