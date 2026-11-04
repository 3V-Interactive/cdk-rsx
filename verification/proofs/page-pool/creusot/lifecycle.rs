//! Connect independently checked initializer and saved-image contracts.
use super::*;
use super::initialize::initialized;
use super::queries::committed_model;
use super::validation::{config_well_formed, config_control, saved_header, saved_coverage, saved_valid};

#[check(ghost)]
#[requires(initialized(*words, config, pages))]
#[ensures(config_well_formed(config))]
#[ensures(saved_valid(*words, config, pages))]
pub(super) fn initialized_is_saved_valid(words: Snapshot<Seq<u64>>, config: Config, pages: usize) {
    proof_assert!(config_well_formed(config));
    proof_assert!(initialize::protected_run(config).start == validation::protected_model(config).start);
    proof_assert!(initialize::protected_run(config).count == validation::protected_model(config).count);
    proof_assert!(word_at(*words, HEADER_OFFSET, 0usize) == pages as u64);
    proof_assert!(committed_model(*words) == pages);
    proof_assert!(word_at(*words, HEADER_OFFSET, 1usize) == !(pages as u64));
    proof_assert!(word_at(*words, HEADER_OFFSET, 4usize) == config.max_pages as u64);
    proof_assert!(word_at(*words, HEADER_OFFSET, 5usize) == METADATA_END as u64);
    proof_assert!(word_at(*words, HEADER_OFFSET, 6usize) == config.reserved_pages as u64);
    proof_assert!(word_at(*words, HEADER_OFFSET, 7usize) == config.alignment_origin as u64);
    proof_assert!(word_at(*words, HEADER_OFFSET, 2usize) == 0u64);
    proof_assert!(word_at(*words, HEADER_OFFSET, 3usize) == !0u64);
    proof_assert!(word_at(*words, ROOT_BYTES, 0usize) == validation::protected_model(config).start as u64);
    proof_assert!(word_at(*words, ROOT_BYTES, 1usize) == validation::protected_model(config).count as u64);
    proof_assert!(saved_header(*words, config, pages));
    proof_assert!(forall<q: usize> q < MAX_PAGES ==>
        (owner_bits(*words, q) == 3u64) == config_control(config, q));
    proof_assert!(forall<q: usize> pages <= q && q < MAX_PAGES ==>
        !config_control(config, q));
    proof_assert!(saved_coverage(*words, config));
}
