#![allow(missing_docs)]
#![allow(clippy::wildcard_imports)]

use {
    crate::{Predicate, consts::*},
    ekg_identifier::{
        NS_ANNOTATION,
        NS_BN,
        NS_DATA_ELEMENT,
        NS_PERSONA,
        NS_SBE,
        NS_SDLC,
        NS_STORY,
        NS_STORY_IMPL_SPARQL,
        NS_USE_CASE,
    },
    lazy_static::lazy_static,
};

// Predicates
#[rustfmt::skip]
lazy_static! {
    pub static ref PREDICATE_ANNOTATION_SLUG: Predicate<'static> = Predicate::declare(&NS_ANNOTATION, LN_SLUG);
    pub static ref PREDICATE_BN_PREDICATE: Predicate<'static> = Predicate::declare(&NS_BN, LN_PREDICATE);
    pub static ref PREDICATE_BN_SUBJECT: Predicate<'static> = Predicate::declare(&NS_BN, LN_SUBJECT);
    pub static ref PREDICATE_DATA_ELEMENT_DATA_ELEMENT: Predicate<'static> = Predicate::declare(&NS_DATA_ELEMENT, LN_DATA_ELEMENT_LINK);
    pub static ref PREDICATE_DATA_ELEMENT_KEY: Predicate<'static> = Predicate::declare(&NS_DATA_ELEMENT, LN_KEY);
    pub static ref PREDICATE_DATA_ELEMENT_TYPE: Predicate<'static> = Predicate::declare(&NS_DATA_ELEMENT, LN_TYPE);
    pub static ref PREDICATE_DATA_ELEMENT_PREDICATE: Predicate<'static> = Predicate::declare(&NS_DATA_ELEMENT, LN_PREDICATE);
    pub static ref PREDICATE_DATA_ELEMENT_RDFS_CLASS: Predicate<'static> = Predicate::declare(&NS_DATA_ELEMENT, LN_RDFS_CLASS);
    pub static ref PREDICATE_DATA_ELEMENT_USED_IN_USE_CASE: Predicate<'static> = Predicate::declare(&NS_DATA_ELEMENT, LN_USED_IN_USE_CASE);
    pub static ref PREDICATE_PERSONA_IS_SUB_PERSONA_OF: Predicate<'static> = Predicate::declare(&NS_PERSONA, LN_IS_SUB_PERSONA_OF);
    pub static ref PREDICATE_PERSONA_KEY: Predicate<'static> = Predicate::declare(&NS_PERSONA, LN_KEY);
    pub static ref PREDICATE_SBE_DATA_ELEMENT_VALUE: Predicate<'static> = Predicate::declare(&NS_SBE, LN_DATA_ELEMENT_VALUE);
    pub static ref PREDICATE_SBE_GIVEN: Predicate<'static> = Predicate::declare(&NS_SBE, LN_GIVEN);
    pub static ref PREDICATE_SBE_DATA_ELEMENT: Predicate<'static> = Predicate::declare(&NS_SBE, LN_DATA_ELEMENT_LINK);
    pub static ref PREDICATE_SBE_HAS_DATASET: Predicate<'static> = Predicate::declare(&NS_SBE, LN_HAS_DATASET);
    pub static ref PREDICATE_SBE_HAS_GRAPH: Predicate<'static> = Predicate::declare(&NS_SBE, LN_HAS_GRAPH);
    pub static ref PREDICATE_SBE_HAS_SCENARIO: Predicate<'static> = Predicate::declare(&NS_SBE, LN_HAS_SCENARIO);
    pub static ref PREDICATE_SBE_THEN: Predicate<'static> = Predicate::declare(&NS_SBE, LN_THEN);
    pub static ref PREDICATE_SBE_VALUE: Predicate<'static> = Predicate::declare(&NS_SBE, LN_VALUE);
    pub static ref PREDICATE_SBE_WHEN: Predicate<'static> = Predicate::declare(&NS_SBE, LN_WHEN);
    pub static ref PREDICATE_SDLC_STATUS: Predicate<'static> = Predicate::declare(&NS_SDLC, LN_STATUS);
    pub static ref PREDICATE_STORY_CREATES: Predicate<'static> = Predicate::declare(&NS_STORY, LN_CREATES);
    pub static ref PREDICATE_STORY_INPUT: Predicate<'static> = Predicate::declare(&NS_STORY, LN_INPUT);
    pub static ref PREDICATE_STORY_OUTPUT: Predicate<'static> = Predicate::declare(&NS_STORY, LN_OUTPUT);
    pub static ref PREDICATE_STORY_IMPLEMENTED_BY: Predicate<'static> = Predicate::declare(&NS_STORY, LN_IMPLEMENTED_BY);
    pub static ref PREDICATE_STORY_IMPL_SPARQL_FILE_NAME: Predicate<'static> = Predicate::declare(&NS_STORY_IMPL_SPARQL, LN_FILE_NAME);
    pub static ref PREDICATE_STORY_IMPL_SPARQL_FLAVOR: Predicate<'static> = Predicate::declare(&NS_STORY_IMPL_SPARQL, LN_FLAVOR);
    pub static ref PREDICATE_STORY_IMPL_SPARQL_STATEMENT: Predicate<'static> = Predicate::declare(&NS_STORY_IMPL_SPARQL, LN_SPARQL_STATEMENT);
    pub static ref PREDICATE_STORY_IS_MANDATORY: Predicate<'static> = Predicate::declare(&NS_STORY, LN_IS_MANDATORY);
    pub static ref PREDICATE_STORY_IS_SERVER_PROVIDED: Predicate<'static> = Predicate::declare(&NS_STORY, LN_IS_SERVER_PROVIDED);
    pub static ref PREDICATE_STORY_PART_OF_USE_CASE: Predicate<'static> = Predicate::declare(&NS_STORY, LN_PART_OF_USE_CASE);
    pub static ref PREDICATE_STORY_PLAYED_BY: Predicate<'static> = Predicate::declare(&NS_STORY, LN_PLAYED_BY);
    pub static ref PREDICATE_USE_CASE_PART_OF: Predicate<'static> = Predicate::declare(&NS_USE_CASE, LN_PART_OF);
    pub static ref PREDICATE_USE_CASE_USED_IN: Predicate<'static> = Predicate::declare(&NS_USE_CASE, LN_USED_IN);
}
