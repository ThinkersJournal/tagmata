// SPDX-License-Identifier: MIT OR Apache-2.0
use tagmata::Identity;

#[test]
fn accessors_return_their_own_part_and_display_is_name_version() {
    const ID: Identity = Identity::new("ant", "1.2.3", "Does a thing.");
    assert_eq!(ID.name(), "ant");
    assert_eq!(ID.version(), "1.2.3");
    assert_eq!(ID.about(), "Does a thing.");
    assert_eq!(ID.to_string(), "ant 1.2.3");
}

#[test]
#[should_panic(expected = "name is empty")]
fn an_empty_name_is_refused() {
    let _ = Identity::new("", "1", "a");
}

#[test]
#[should_panic(expected = "version is empty")]
fn an_empty_version_is_refused() {
    let _ = Identity::new("n", "", "a");
}

#[test]
#[should_panic(expected = "about text is empty")]
fn an_empty_about_is_refused() {
    let _ = Identity::new("n", "1", "");
}
