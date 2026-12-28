// SPDX-License-Identifier: MIT OR Apache-2.0
use std::process::Command;

#[test]
fn the_readme_hello_is_the_example_file() {
    let readme = include_str!("../README.md").replace("\r\n", "\n");
    let example = include_str!("../examples/hello.rs").replace("\r\n", "\n");
    assert!(readme.contains(&format!("```rust\n{example}```\n")));
}

#[test]
fn the_example_prints_name_version_and_exits_0_or_2() {
    let run = |args: &[&str]| {
        Command::new(env!("CARGO"))
            .args([
                "run",
                "--quiet",
                "--locked",
                "--package",
                "tagmata",
                "--example",
                "hello",
                "--",
            ])
            .args(args)
            .output()
            .unwrap()
    };
    let version = run(&["--version"]);
    assert_eq!(version.status.code(), Some(0));
    assert_eq!(
        String::from_utf8_lossy(&version.stdout).trim_end(),
        format!("tagmata {}", env!("CARGO_PKG_VERSION"))
    );
    let usage = run(&[]);
    assert_eq!(usage.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&usage.stdout).contains(env!("CARGO_PKG_DESCRIPTION")));
}

#[cfg(feature = "check")]
#[test]
fn our_own_description_and_tagline_agree() {
    tagmata::check::one_sentence(
        env!("CARGO_PKG_DESCRIPTION"),
        include_str!("../README.md"),
        None,
    )
    .unwrap();
}

#[test]
fn the_readme_http_hello_is_the_example_file() {
    let readme = include_str!("../README.md").replace("\r\n", "\n");
    let example = include_str!("../examples/http_hello.rs").replace("\r\n", "\n");
    assert!(readme.contains(&format!("```rust\n{example}```\n")));
}
