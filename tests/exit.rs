// SPDX-License-Identifier: MIT OR Apache-2.0
use std::process::ExitCode;
use tagmata::Exit;

tagmata::exit_codes! {
    enum Gapped { Done = 0, Red = 3, Timeout = 4 }
}

#[test]
fn the_base_is_0_ok_1_failure_2_usage() {
    assert_eq!(Exit::Ok.code(), 0);
    assert_eq!(Exit::Failure.code(), 1);
    assert_eq!(Exit::Usage.code(), 2);
    assert_eq!(Exit::CODES, [0, 1, 2]);
}

#[test]
fn a_declared_set_keeps_its_own_numbers() {
    assert_eq!(Gapped::CODES, [0, 3, 4]);
    assert_eq!(
        [Gapped::Done, Gapped::Red, Gapped::Timeout].map(Gapped::code),
        [0, 3, 4]
    );
}

#[test]
fn converts_to_the_process_exit_code() {
    // `ExitCode` has no `PartialEq`; its `Debug` carries the number.
    assert_eq!(
        format!("{:?}", ExitCode::from(Gapped::Timeout)),
        format!("{:?}", ExitCode::from(4))
    );
}
