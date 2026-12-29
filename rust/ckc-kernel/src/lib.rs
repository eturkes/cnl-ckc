// Lint posture (gate = clippy -D warnings): ghost erasure hides spec/proof
// items from rustc, so the unused/dead families stay off; the clippy families
// below propose std APIs without a vstd spec (`is_empty`, `vec!`,
// `RangeInclusive::contains`, slices in place of `&Vec` views, `?`) or count
// ghost parameters against arity/type-size limits (or as used only in recursion: their
// spec uses are erased).
#![allow(unused_variables, dead_code, unused_imports)]
#![allow(
    clippy::ptr_arg,
    clippy::len_zero,
    clippy::vec_init_then_push,
    clippy::manual_range_contains
)]
#![allow(
    clippy::question_mark,
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::only_used_in_recursion
)]
// Rewrites clippy proposes here (closures, `matches!`, `if let`,
// `unwrap_or_default`, collapsed branches) change the proof obligations
// Verus sees for no exec gain.
#![allow(
    clippy::single_match,
    clippy::needless_match,
    clippy::match_like_matches_macro,
    clippy::manual_map,
    clippy::manual_filter,
    clippy::manual_unwrap_or_default,
    clippy::manual_unwrap_or,
    clippy::unnecessary_unwrap,
    clippy::if_same_then_else,
    clippy::collapsible_if,
    clippy::collapsible_match,
    clippy::needless_return,
    clippy::let_and_return,
    non_shorthand_field_patterns
)]
// Verified kernel: `contract` = trusted manifest-pinned binding surface;
// every other module = uninspected impl+proofs whose sole review is
// `cargo verus verify`.
#[cfg(test)]
mod agg_tests;
mod align_impl;
mod arith_impl;
mod arith_mag;
mod arith_sound;
#[cfg(test)]
mod cix3_tests;
#[cfg(test)]
mod cix_tests;
mod compare_decimal;
mod compare_impl;
mod compare_schema;
pub mod contract;
mod k2_aggregate;
mod k2_answers;
mod k2_bridge;
mod k2_buckets;
mod k2_db;
mod k2_engine;
mod k2_impl;
mod k2_index;
mod k2_load;
mod k2_manifest;
mod k2_output;
mod k2_payload;
mod k2_recursion;
mod k2_reject;
mod k2_rewrite;
mod k2_select;
mod k2_sort;
mod k2_store;
mod k2_term;
mod k2_walk;
mod k3_adapter;
mod k3_coords;
mod k3_front;
mod k3_identity;
mod k3_impl;
mod k3_join;
mod k3_machine;
mod k3_materialize;
mod k3_number;
mod k3_print;
mod k3_probe;
mod k3_rows;
mod k3_safe;
mod k3_select;
pub mod k3_sound;
mod k3_state;
mod k4_bundle;
mod k4_bytes;
mod k4_classify;
mod k4_coverage;
mod k4_coverage_rows;
mod k4_evidence;
mod k4_file_checks;
mod k4_impl;
mod k4_ledger;
mod k4_lexdata;
mod k4_lexicon;
mod k4_lexparse;
mod k4_manifest;
mod k4_numbers;
mod k4_payload;
mod k4_render;
mod k4_rows;
mod k4_scalar;
mod k4_search;
mod k4_set;
mod k4_word_rows;
mod k4_words;
mod k5_bytes;
mod k5_chrome;
mod k5_codes;
mod k5_copy;
mod k5_copy_match;
mod k5_document;
mod k5_document_data;
mod k5_exclusion;
mod k5_form;
mod k5_frame;
mod k5_guideline;
mod k5_highlight;
mod k5_html;
mod k5_impl;
mod k5_index;
mod k5_keys;
mod k5_ledger;
mod k5_meanings;
mod k5_model;
mod k5_payload;
mod k5_post;
mod k5_prepared;
mod k5_records;
mod k5_records_page;
mod k5_render;
mod k5_response;
mod k5_route;
mod k5_sound;
mod k5_sound_build;
mod k5_sound_chrome;
mod k5_sound_codes;
mod k5_sound_context;
mod k5_sound_corpus;
mod k5_sound_document;
mod k5_sound_encoding;
mod k5_sound_escape;
mod k5_sound_guideline;
mod k5_sound_highlight;
mod k5_sound_literals;
mod k5_sound_meanings;
mod k5_sound_model;
mod k5_sound_pages;
mod k5_sound_patterns;
mod k5_sound_payload;
mod k5_sound_post;
mod k5_sound_record_source;
mod k5_sound_records;
mod k5_sound_reflect;
mod k5_sound_registry;
mod k5_sound_scan;
mod k5_sound_source;
mod k5_sound_summary;
mod k5_sound_superseded;
mod k5_superseded;
mod k5_text;
mod k5_titles;
mod k5_url;
mod k5_utf8;
#[cfg(test)]
mod kca_tests;
#[cfg(test)]
mod kcm_tests;
#[cfg(test)]
mod ldg_tests;
#[cfg(test)]
mod rsm_tests;
#[cfg(test)]
mod rsp_tests;

mod m6_ante;
mod m6_arith;
mod m6_assemble;
mod m6_bfr;
mod m6_bind;
mod m6_body;
mod m6_cands;
mod m6_cell;
mod m6_compare;
mod m6_compare_refs;
mod m6_cover;
mod m6_ctx;
mod m6_custody;
mod m6_default;
mod m6_doc;
mod m6_drs;
mod m6_dump;
mod m6_enter;
mod m6_entry;
mod m6_expand;
mod m6_extent;
mod m6_flat;
mod m6_formula;
mod m6_fragment;
mod m6_group;
mod m6_hd;
mod m6_head;
mod m6_impl;
mod m6_judgment;
mod m6_lockstep;
mod m6_model;
mod m6_normal;
mod m6_numeral;
mod m6_order;
#[cfg(test)]
mod m6_order_tests;
mod m6_payload;
mod m6_project;
mod m6_query;
mod m6_query_drs;
mod m6_query_markers;
mod m6_refs;
mod m6_rules;
mod m6_safety;
mod m6_scope;
mod m6_setup;
mod m6_step;
mod m6_supersession;
mod m6_symbols;
mod m6_term;
mod m6_vars;
mod m6_whole;
mod m6_witness;
mod m7_annotate;
mod m7_q12;
mod m7_strength;
mod m7_supersession;
mod m7_temporal;
mod mc_admit;
mod mc_answer;
mod mc_g1;
mod mc_join;
mod mc_model;
mod mc_order;
mod mc_patient;
mod mc_proof;
mod mc_safe;
mod mc_subst;
mod mc_term;
mod ord_map;
mod release_impl;
mod release_rows;
mod release_sort;
mod resolve_data;
mod resolve_impl;
mod resolve_text;
mod v1_impl;
mod v1_read;
mod v1_term_impl;
#[cfg(test)]
mod vbd_tests;
mod wf_abs;
mod wf_ask;
mod wf_chains;
mod wf_check;
mod wf_command;
mod wf_compile;
mod wf_cycle;
mod wf_eval;
mod wf_finite;
mod wf_gate;
mod wf_growth;
mod wf_inst;
mod wf_join;
mod wf_level;
mod wf_load;
mod wf_may;
mod wf_model;
mod wf_names;
mod wf_order;
mod wf_out;
mod wf_pair;
mod wf_pairs;
mod wf_patient;
mod wf_plan;
mod wf_rank;
mod wf_rename;
mod wf_rows;
mod wf_rules;
mod wf_run;
mod wf_settled;
mod wf_skew;
mod wf_sorts;
mod wf_stand;
mod wf_standard;
mod wf_symbol;
mod wf_terms;
mod wf_verdict;
mod wf_warm;
mod wf_weigh;

pub use ckc_spec::align::{ECheck, EModel, EResolve, EResolved, ESpan};
pub use ckc_spec::check::{
    EBundle, ECoverage, ECoverageRow, EDecision, EEvidence, EFileSrc, ERendered, EStatus, EVerdict,
};
pub use ckc_spec::model::EMcInput;
pub use ckc_spec::release::EMember;
pub use ckc_spec::replay::{EOut, ERow, ESrc};
pub use ckc_spec::ui::{
    EDocument, EGuideline, EPage, EPiece, EPostDocument, EPostGuideline, EPostOutcome, EPostState,
    ERecord, ERequest, EResponse,
};
pub use ckc_spec::v1text::EV1Verdict;
pub use ckc_spec::wfm::{EAsk, EProducerKind, EResource, EWfOutcome};
pub use k5_prepared::{IndexRow, Prepared};
pub use wf_warm::EWarm;

#[cfg(test)]
mod wf_seam;
