//! This module serves additional documentations and no code.

#![allow(clippy::doc_overindented_list_items)]

#[allow(unused_imports)]
use crate::*;

#[doc = include_str!("_docs/conformance.md")]
pub mod conformance {}

#[doc = include_str!("_docs/formal_intro.md")]
pub mod formal_intro {}

#[cfg_attr(feature = "gmp", doc = include_str!("_docs/intro.md"))]
pub mod intro {}
