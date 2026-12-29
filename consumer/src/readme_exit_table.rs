// SPDX-License-Identifier: MIT OR Apache-2.0
tagmata::exit_codes! {
    pub enum Status { Done = 0, Failure = 1, Usage = 2, CiRed = 3 }
}

#[test]
fn documented() {
    tagmata::check::exit_table(
        include_str!("../docs/REFERENCE.md"),
        "Exit statuses",
        &Status::CODES,
    )
    .unwrap();
}
