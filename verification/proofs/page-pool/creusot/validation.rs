//! Saved-format contract for the production startup authority scanner.
use super::*;
use super::partition::partition;
use super::queries::committed_model;
use super::updates::{boundary_consistent, table_bit};
use super::validation_helpers::*;
use super::provider::{observed_pages, page_count, physical_bound, physical_words};

#[logic(open(super))]
pub(super) fn protected_model(config: Config) -> Run {
    match config.protected {
        Some(run) => run,
        None => Run { start: 0usize, count: 0usize },
    }
}

#[logic(open(super))]
pub(super) fn config_well_formed(config: Config) -> bool {
    pearlite! {
        0usize < config.reserved_pages && config.reserved_pages <= config.max_pages
        && config.max_pages <= MAX_PAGES
        && match config.protected {
            None => true,
            Some(run) => config.reserved_pages <= run.start && 0usize < run.count
                && run.start <= config.max_pages && run.count <= config.max_pages - run.start,
        }
    }
}

#[logic(open(super))]
pub(super) fn config_control(config: Config, page: usize) -> bool {
    pearlite! {
        page < config.reserved_pages || (protected_model(config).start <= page
            && page@ < protected_model(config).start@ + protected_model(config).count@)
    }
}

#[logic(open(super))]
pub(super) fn saved_header(words: Seq<u64>, config: Config, physical_pages: usize) -> bool {
    pearlite! {
        config.reserved_pages <= committed_model(words) && committed_model(words) <= config.max_pages
        && committed_model(words) == physical_pages
        && word_at(words, HEADER_OFFSET, 1usize) == !(committed_model(words) as u64)
        && word_at(words, HEADER_OFFSET, 4usize) == config.max_pages as u64
        && word_at(words, HEADER_OFFSET, 5usize) == METADATA_END as u64
        && word_at(words, HEADER_OFFSET, 6usize) == config.reserved_pages as u64
        && word_at(words, HEADER_OFFSET, 7usize) == config.alignment_origin as u64
        && word_at(words, HEADER_OFFSET, 2usize) <= 1u64
        && word_at(words, HEADER_OFFSET, 3usize) == !word_at(words, HEADER_OFFSET, 2usize)
        && word_at(words, ROOT_BYTES, 0usize) == protected_model(config).start as u64
        && word_at(words, ROOT_BYTES, 1usize) == protected_model(config).count as u64
    }
}

#[logic(open(super))]
pub(super) fn saved_coverage(words: Seq<u64>, config: Config) -> bool {
    pearlite! {
        forall<p: usize> p < MAX_PAGES ==>
            ((owner_bits(words, p) == 3u64) == config_control(config, p))
            && (committed_model(words) <= p ==> owner_bits(words, p) == 0u64)
    }
}

#[logic(open(super))]
pub(super) fn coverage_prefix(words: Seq<u64>, config: Config, pages: usize, cursor: Int) -> bool {
    pearlite! {
        forall<p: usize> p < MAX_PAGES && p@ < cursor ==>
            ((owner_bits(words, p) == 3u64) == config_control(config, p))
            && (pages <= p ==> owner_bits(words, p) == 0u64)
    }
}

#[logic(open(super))]
pub(super) fn free_prefix(words: Seq<u64>, cursor: Int) -> bool {
    pearlite! { forall<n: usize> n < OWNER_WORDS && n@ < cursor ==>
        free_bit(words, n) == has_free(word_at(words, OWNER_OFFSET, n)) }
}

#[logic(open(super))]
pub(super) fn boundary_prefix(words: Seq<u64>, table: usize, summary: usize, cursor: Int) -> bool {
    pearlite! { forall<n: usize> n < BOUNDARY_WORDS && n@ < cursor ==>
        table_bit(words, summary, n) == (word_at(words, table, n) != 0u64) }
}

#[logic(open(super))]
pub(super) fn saved_valid(words: Seq<u64>, config: Config, physical_pages: usize) -> bool {
    pearlite! {
        well_sized(words) && saved_header(words, config, physical_pages)
        && saved_coverage(words, config) && partition(words) && free_consistent(words)
        && boundary_consistent(words, HEAD_OFFSET, HEAD_SUMMARY_OFFSET)
        && boundary_consistent(words, END_OFFSET, END_SUMMARY_OFFSET)
    }
}


impl<B: Backing + provider::ResourceBacking> Pool<B> {
    #[erasure(Pool::<B>::validate)]
    #[bitwise_proof]
    #[requires(config_well_formed(self.config))]
    #[requires(well_sized(physical_words(**physical)))]
    #[requires(physical_bound(self.backing, **physical))]
    #[ensures((result == Ok(())) == saved_valid(physical_words(**physical), self.config, page_count(**physical)))]
    #[ensures(result == Ok(()) || result == Err(PoolError::Corrupt))]
    pub(super) fn validate_proof(&self, physical: Ghost<&PhysicalState>) -> Result<(), PoolError> {
        let words = ghost!((**physical).control());
        let image = snapshot!(control_words(**words));
        let config = snapshot!(self.config);
        let pages = self.committed_pages_proof(words);
        if pages < self.config.reserved_pages
            || pages > self.config.max_pages
            || pages != observed_pages(&self.backing, physical)
            || self.read_proof(HEADER_OFFSET + 8, words) != !(pages as u64)
            || self.read_proof(HEADER_OFFSET + 32, words) != self.config.max_pages as u64
            || self.read_proof(HEADER_OFFSET + 40, words) != METADATA_END as u64
            || self.read_proof(HEADER_OFFSET + 48, words) != self.config.reserved_pages as u64
            || self.read_proof(HEADER_OFFSET + 56, words) != self.config.alignment_origin as u64
        {
            return Err(PoolError::Corrupt);
        }
        self.installed_proof(words)?;
        let protected = self.config.protected.unwrap_or(Run { start: 0, count: 0 });
        if self.read_proof(ROOT_BYTES, words) != protected.start as u64
            || self.read_proof(ROOT_BYTES + 8, words) != protected.count as u64
        {
            return Err(PoolError::Corrupt);
        }
        proof_assert!(protected.start == protected_model(*config).start && protected.count == protected_model(*config).count);
        proof_assert!(committed_model(*image) == pages);
        proof_assert!(config.reserved_pages <= pages && pages <= config.max_pages && pages == page_count(**physical));
        proof_assert!(word_at(*image, HEADER_OFFSET, 1usize) == !(pages as u64));
        proof_assert!(word_at(*image, HEADER_OFFSET, 4usize) == config.max_pages as u64);
        proof_assert!(word_at(*image, HEADER_OFFSET, 5usize) == METADATA_END as u64);
        proof_assert!(word_at(*image, HEADER_OFFSET, 6usize) == config.reserved_pages as u64);
        proof_assert!(word_at(*image, HEADER_OFFSET, 7usize) == config.alignment_origin as u64);
        proof_assert!(word_at(*image, HEADER_OFFSET, 2usize) <= 1u64);
        proof_assert!(word_at(*image, HEADER_OFFSET, 3usize) == !word_at(*image, HEADER_OFFSET, 2usize));
        proof_assert!(word_at(*image, ROOT_BYTES, 0usize) == protected_model(*config).start as u64
            && word_at(*image, ROOT_BYTES, 1usize) == protected_model(*config).count as u64);
        proof_assert!(saved_header(*image, *config, page_count(**physical)));
        let mut active = 0;
        #[invariant(scan_prefix(*image, produced.len(), active))]
        #[invariant(coverage_prefix(*image, *config, pages, produced.len()))]
        for p in 0..MAX_PAGES {
            let before = snapshot!(active);
            ghost!(scanned_owner_range(image, p));
            ghost!(partition_scan_accepts(image, p, before));
            let owner = self.owner_proof(p, words);
            let head = self.bit_proof(HEAD_OFFSET, p, words);
            let end = self.bit_proof(END_OFFSET, p, words);
            let control = p < self.config.reserved_pages
                || (p >= protected.start && p < protected.start + protected.count);
            proof_assert!(owner as u64 == owner_bits(*image, p));
            ghost!(control_guard(config, protected, p, control));
            if (control && owner != Owner::Control as u8)
                || (!control && owner == Owner::Control as u8)
                || (p >= pages && owner != 0)
            {
                return Err(PoolError::Corrupt);
            }
            ghost!(coverage_step(image, config, pages, p));
            let checked = if owner == 0 {
                if active != 0 || head || end {
                    return Err(PoolError::Corrupt);
                }
            } else {
                if head {
                    if active != 0 {
                        return Err(PoolError::Corrupt);
                    }
                    active = owner;
                }
                if active != owner {
                    return Err(PoolError::Corrupt);
                }
                if end {
                    active = 0;
                }
            };
            ghost!(scan_step(image, p, before, active));
            checked
        }
        ghost!(partition_scan_closed(image, active));
        if active != 0 {
            return Err(PoolError::Corrupt);
        }
        ghost!(scan_complete(image, active));
        proof_assert!(saved_coverage(*image, *config));
        #[invariant(free_prefix(*image, produced.len()))]
        for n in 0..OWNER_WORDS {
            let w = self.word_proof(OWNER_OFFSET, n, words);
            let free = !(w | (w >> 1)) & EVEN_BITS != 0;
            let checked = if (self.word_proof(FREE_OFFSET, n / 64, words) & (1 << (n % 64)) != 0) != free {
                return Err(PoolError::Corrupt);
            };
            ghost!(free_scan_step(image, n));
            checked
        }
        proof_assert!(free_consistent(*image));
        #[invariant(forall<i> 0 <= i && i < produced.len() ==>
            boundary_consistent(*image, produced[i].0, produced[i].1))]
        for (table, summary) in [
            (HEAD_OFFSET, HEAD_SUMMARY_OFFSET),
            (END_OFFSET, END_SUMMARY_OFFSET),
        ] {
            proof_assert!((table == HEAD_OFFSET && summary == HEAD_SUMMARY_OFFSET)
                || (table == END_OFFSET && summary == END_SUMMARY_OFFSET));
            let checked = {
                #[invariant(boundary_prefix(*image, table, summary, produced.len()))]
                for n in 0..BOUNDARY_WORDS {
                    let checked = if (self.word_proof(summary, n / 64, words) & (1 << (n % 64)) != 0) != (self.word_proof(table, n, words) != 0)
                    {
                        return Err(PoolError::Corrupt);
                    };
                    ghost!(boundary_scan_step(image, table, summary, n));
                    checked
                }
            };
            proof_assert!(boundary_prefix(*image, table, summary, BOUNDARY_WORDS@));
            proof_assert!(boundary_consistent(*image, table, summary));
            checked
        }
        proof_assert!(boundary_consistent(*image, HEAD_OFFSET, HEAD_SUMMARY_OFFSET));
        proof_assert!(boundary_consistent(*image, END_OFFSET, END_SUMMARY_OFFSET));
        proof_assert!(saved_valid(*image, *config, page_count(**physical)));
        Ok(())
    }
}
