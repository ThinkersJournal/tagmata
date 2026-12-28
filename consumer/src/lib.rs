// SPDX-License-Identifier: MIT OR Apache-2.0
//! A stand-in Ant: `identity!()` here must report this package, not tagmata.

/// This package's identity, built at compile time.
pub const ID: tagmata::Identity = tagmata::identity!();

// The README's `check` snippets, compiled and run here because their paths lead to this package's files.
#[cfg(feature = "check")]
pub mod readme_exit_table;
#[cfg(feature = "check")]
pub mod readme_one_sentence;
