// SPDX-License-Identifier: MIT OR Apache-2.0
//! A stand-in Ant: `identity!()` here must report this package, not tagmata.

/// This package's identity, built at compile time.
pub const ID: tagmata::Identity = tagmata::identity!();
