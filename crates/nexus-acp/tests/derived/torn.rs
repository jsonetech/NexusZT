use nexus_acp::receipt::append_line_durably;

/// Cutting the last write at any byte never leaves a fragment inside the log.
#[test]
fn a_cut_at_any_byte_never_ends_up_in_the_middle() {
    let dir = std::env::temp_dir().join(format!("nx-torn-acp-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let first = br#"{"n":1}"#;
    let cut = "{\"n\":2,\"s\":\"ñ€\",\"o\":{\"k\":[1,2]}}".as_bytes();
    let next = br#"{"n":3}"#;
    for at in 1..=cut.len() {
        let log = dir.join(format!("{at}.jsonl"));
        let mut bytes = [first.as_slice(), b"\n"].concat();
        bytes.extend_from_slice(&cut[..at]);
        std::fs::write(&log, bytes).unwrap();
        append_line_durably(&log, next).unwrap();
        let text = std::fs::read(&log).unwrap();
        let mut want = [first.as_slice(), b"\n"].concat();
        if at == cut.len() {
            want.extend_from_slice(cut);
            want.push(b'\n');
        }
        want.extend_from_slice(next);
        want.push(b'\n');
        assert_eq!(text, want, "cut at {at}");
    }
    std::fs::remove_dir_all(&dir).unwrap();
}
