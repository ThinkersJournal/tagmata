// SPDX-License-Identifier: MIT OR Apache-2.0
use tagmata_consumer::ID;

#[test]
fn identity_is_the_calling_package_not_tagmata() {
    assert_eq!(ID.name(), "tagmata-consumer");
    assert_eq!(ID.version(), env!("CARGO_PKG_VERSION"));
    assert_eq!(ID.about(), "A stand-in Ant for tagmata's tests.");
}
