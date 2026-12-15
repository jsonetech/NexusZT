#[allow(dead_code)]
#[path = "../src/lib.rs"]
mod xtask;

use xtask::arch::has_std_path;

#[test]
fn rejects_a_real_std_path() {
    assert!(has_std_path(
        "use std::collections::BTreeSet;\nlet values = BTreeSet::new();\n"
    ));
}

#[test]
fn accepts_alloc_and_core_paths() {
    assert!(!has_std_path(
        "use alloc::vec::Vec;\nuse core::fmt;\nlet values: Vec<fmt::Error> = Vec::new();\n"
    ));
}

#[test]
fn ignores_std_paths_in_comments() {
    assert!(!has_std_path(
        "// std::collections::BTreeSet\n/* std::vec::Vec */\n/* outer /* std::string::String */ inner */\n"
    ));
}

#[test]
fn ignores_std_paths_in_string_literals() {
    assert!(!has_std_path(
        "let text = \"std::collections::BTreeSet\";\nlet escaped = \"prefix \\\" std::vec::Vec\";\n"
    ));
}

#[test]
fn ignores_std_paths_in_raw_strings() {
    assert!(!has_std_path(
        "let text = r#\"std::collections::BTreeSet \" still raw\"#;\n"
    ));
}

#[test]
fn detects_std_path_after_char_literal_containing_quote() {
    assert!(has_std_path(
        "let double_quote = '\"'; let values = std::vec::Vec::<u8>::new();\n"
    ));
}

#[test]
fn detects_std_path_after_literals_and_lifetimes() {
    assert!(has_std_path(
        "fn example<'a>(value: &'a str) -> std::string::String { value.to_owned() }\n"
    ));
}
