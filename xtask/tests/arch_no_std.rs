#[allow(dead_code)]
#[path = "../src/arch.rs"]
mod arch;

use arch::has_no_std_attribute;

#[test]
fn accepts_plain_no_std_attribute() {
    assert!(has_no_std_attribute("#![no_std]\n"));
}

#[test]
fn accepts_no_std_attribute_with_whitespace() {
    assert!(has_no_std_attribute("#![ no_std ]\n"));
}

#[test]
fn rejects_missing_no_std_attribute() {
    assert!(!has_no_std_attribute("pub fn example() {}\n"));
}

#[test]
fn rejects_commented_out_no_std_attribute() {
    assert!(!has_no_std_attribute("// #![no_std]\n"));
}
