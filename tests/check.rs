// SPDX-License-Identifier: MIT OR Apache-2.0
#![cfg(feature = "check")]

use tagmata::check::{exit_table, one_sentence};

const SENTENCE: &str = "Does a thing, well.";

fn says(result: Result<(), tagmata::check::Mismatch>, part: &str) {
    let message = result.expect_err("should have failed").to_string();
    assert!(message.contains(part), "{message}");
}

#[test]
fn agreeing_texts_pass() {
    let readme = "# ant\r\n\r\n[![CI](x)](y)\r\n<!-- note -->\r\n![logo](z)\r\n\r\nDoes a thing,\r\nwell.\r\n\r\nMore.\r\n";
    one_sentence(
        SENTENCE,
        readme,
        Some("name = \"Ant\"\nsentence = \"Does a thing, well.\"\n"),
    )
    .unwrap();
    one_sentence(SENTENCE, "# ant\nDoes a thing, well.\n## Next\n", None).unwrap();
    one_sentence(SENTENCE, "# ant\nDoes a thing, well.\n```sh\n```\n", None).unwrap();
}

#[test]
fn each_differing_text_is_named() {
    let readme = "# ant\n\nDoes a thing, well.\n";
    says(
        one_sentence(SENTENCE, "# ant\n\nDoes a thing, well\n", None),
        "the README tagline differs",
    );
    says(
        one_sentence(SENTENCE, readme, Some("sentence = \"Other.\"")),
        "the card sentence differs",
    );
    says(one_sentence("Other.", readme, None), "description: Other.");
}

#[test]
fn a_missing_text_fails() {
    let readme = "# ant\n\nDoes a thing, well.\n";
    says(one_sentence("", readme, None), "description is empty");
    says(
        one_sentence(SENTENCE, "Does a thing, well.\n", None),
        "no paragraph",
    );
    says(
        one_sentence(SENTENCE, "# ant\n\n## Next\n", None),
        "no paragraph",
    );
    says(
        one_sentence(SENTENCE, readme, Some("name = \"Ant\"")),
        "no `sentence`",
    );
    says(
        one_sentence(SENTENCE, readme, Some("sentence = 3")),
        "no `sentence`",
    );
    says(
        one_sentence(SENTENCE, readme, Some("sentence =")),
        "not TOML",
    );
}

const DOC: &str = "# Ref

```sh
# Exit statuses
```

## Exit statuses

Text first.

| Status | Meaning |
|---|---|
| 0 | done |
| `3` | red |

| 9 | a second table |

## Other

| 7 | x |
";

#[test]
fn a_matching_table_passes_in_any_order() {
    exit_table(DOC, "Exit statuses", &[3, 0]).unwrap();
}

#[test]
fn a_table_that_drifted_fails() {
    says(
        exit_table(DOC, "Exit statuses", &[0, 3, 4]),
        "code 4 is not in the table",
    );
    says(exit_table(DOC, "Exit statuses", &[0]), "the table lists 3");
}

#[test]
fn a_bad_or_absent_table_fails() {
    says(exit_table(DOC, "Missing", &[0]), "no heading");
    says(
        exit_table("## E\n\n## F\n| c |\n|-|\n| 0 |\n", "E", &[0]),
        "no table",
    );
    says(
        exit_table("## E\n| c |\n|-|\n| zero |\n", "E", &[0]),
        "no exit code",
    );
    says(
        exit_table("## E\n| c |\n|-|\n| 0 |\n| 0 |\n", "E", &[0]),
        "listed twice",
    );
}

#[test]
fn debug_is_the_sentence_so_unwrap_shows_it() {
    let error = one_sentence("", "", None).unwrap_err();
    assert_eq!(format!("{error:?}"), error.to_string());
}

#[test]
fn only_a_whole_comment_line_is_skipped() {
    one_sentence("Turns a --> b. -->", "# ant\n\nTurns a --> b. -->\n", None).unwrap();
}
