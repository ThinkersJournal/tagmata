// SPDX-License-Identifier: MIT OR Apache-2.0
#[test]
fn one_sentence() {
    tagmata::check::one_sentence(
        env!("CARGO_PKG_DESCRIPTION"),
        include_str!("../README.md"),
        Some(include_str!("../easyants-card.toml")), // None if you have no card
    )
    .unwrap();
}
