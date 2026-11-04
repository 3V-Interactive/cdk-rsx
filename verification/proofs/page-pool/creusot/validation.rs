//! Saved-format contract for the production startup authority scanner.
use super::*;
use super::partition::partition;
use super::queries::committed_model;
use super::updates::boundary_consistent;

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
pub(super) fn saved_valid(words: Seq<u64>, config: Config, physical_pages: usize) -> bool {
    pearlite! {
        well_sized(words) && saved_header(words, config, physical_pages)
        && saved_coverage(words, config) && partition(words) && free_consistent(words)
        && boundary_consistent(words, HEAD_OFFSET, HEAD_SUMMARY_OFFSET)
        && boundary_consistent(words, END_OFFSET, END_SUMMARY_OFFSET)
    }
}
