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

// `identity!()` reads Cargo's variables, so only a real package without a `description` shows the refusal.
#[test]
fn identity_in_a_package_without_a_description_does_not_compile() {
    let tagmata = env!("CARGO_MANIFEST_DIR").replace('\\', "/");
    let check = |name: &str, description: &str| {
        let package = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
        std::fs::create_dir_all(package.join("src")).unwrap();
        std::fs::write(
            package.join("Cargo.toml"),
            format!(
                "[package]\nname = \"{name}\"\nversion = \"1.0.0\"\nedition = \"2024\"\n{description}\n\
                 [dependencies]\ntagmata = {{ path = \"{tagmata}\" }}\n\n[workspace]\n"
            ),
        )
        .unwrap();
        std::fs::write(
            package.join("src/lib.rs"),
            "pub const ID: tagmata::Identity = tagmata::identity!();\n",
        )
        .unwrap();
        std::process::Command::new(env!("CARGO"))
            .args(["check", "--offline", "--quiet"])
            .env("CARGO_TARGET_DIR", package.join("target"))
            .current_dir(&package)
            .output()
            .unwrap()
    };
    let with = check("with-description", "description = \"Has one.\"\n");
    assert!(
        with.status.success(),
        "{}",
        String::from_utf8_lossy(&with.stderr)
    );
    let without = check("without-description", "");
    let errors = String::from_utf8_lossy(&without.stderr);
    assert!(!without.status.success());
    assert!(errors.contains("the about text is empty"), "{errors}");
}
