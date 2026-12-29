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

// `consumer` compiles and runs these two files; this keeps them the same text as the README's.
#[test]
fn the_readme_check_snippets_are_the_tested_files() {
    let readme = include_str!("../README.md").replace("\r\n", "\n");
    for file in [
        include_str!("../consumer/src/readme_one_sentence.rs"),
        include_str!("../consumer/src/readme_exit_table.rs"),
    ] {
        let file = file.replace("\r\n", "\n");
        let (_spdx, snippet) = file.split_once('\n').unwrap();
        assert!(readme.contains(&format!("```rust,ignore\n{snippet}```\n")));
    }
    assert_eq!(readme.matches("```rust,ignore").count(), 2);

    // The card and the table shown are the ones those two tests read.
    let card = include_str!("../consumer/easyants-card.toml").replace("\r\n", "\n");
    assert!(readme.contains(&format!("```toml\n{card}```\n")));
    let reference = include_str!("../consumer/docs/REFERENCE.md").replace("\r\n", "\n");
    let (_title, table) = reference.split_once("\n\n").unwrap();
    assert!(readme.contains(&format!("```markdown\n{table}```\n")));
}
