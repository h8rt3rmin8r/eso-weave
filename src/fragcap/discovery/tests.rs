use super::*;

pub(super) const GENERATION: &str = "0123456789abcdef0123456789abcdef";
pub(super) const NEXT: &str = "1123456789abcdef0123456789abcdef";
pub(super) const RECORD: &str = r#"{"version":1,"stream_version":2,"plugin_id":"eso.private","host_session_id":"host-1","run_id":"run-1","consumer_url":"ws://127.0.0.1:14567","token_file":"runs/access.token","generation":"0123456789abcdef0123456789abcdef"}"#;

#[test]
fn exact_record_matches_the_published_generation_and_endpoint() {
    let record = parse(RECORD.as_bytes(), GENERATION).unwrap();
    assert_eq!(record.port, 14567);
    assert_eq!(record.run_id, "run-1");
    assert_eq!(record.host_session_id, "host-1");
    assert_eq!(record.plugin_id, "eso.private");
    assert_eq!(record.generation, GENERATION);
    let mut padded = RECORD.as_bytes().to_vec();
    padded.resize(4096, b' ');
    assert!(parse(&padded, GENERATION).is_ok());
    padded.push(b' ');
    assert!(parse(&padded, GENERATION).is_err());
}

#[test]
fn partial_duplicate_or_misdirected_handoffs_have_no_authority() {
    for (from, to) in [
        (r#""version":1"#, r#""version":true"#),
        (r#""version":1"#, r#""version":1,"version":1"#),
        (r#""version":1"#, r#""version":1,"extra":0"#),
        ("stream_version\":2", "stream_version\":3"),
        ("eso.private", "other"),
        ("run-1", ""),
        ("host-1", ""),
        ("runs/access.token", "../access.token"),
        ("runs/access.token", "C:/runs/access.token"),
        ("ws://", "wss://"),
        ("127.0.0.1", "localhost"),
        ("127.0.0.1", "127.0.0.2"),
        ("14567", "0"),
        ("14567", "65536"),
        ("14567", "+123"),
        ("14567", "80/path"),
        ("14567", "80@localhost"),
        ("14567", "80?x"),
        ("14567", "000080"),
        (GENERATION, NEXT),
        ("}", ""),
    ] {
        assert!(parse(RECORD.replace(from, to).as_bytes(), GENERATION).is_err());
    }
    let upper = GENERATION.to_uppercase();
    assert!(parse(RECORD.replace(GENERATION, &upper).as_bytes(), &upper).is_err());
    assert!(parse(&[0xff], GENERATION).is_err());
}

#[test]
fn accepts_only_the_bounded_url_safe_credential() {
    for len in [31, 32, 128, 129] {
        let input = format!("{}\r\n", "_".repeat(len));
        assert_eq!(
            credential(input.as_bytes()).is_some(),
            (32..=128).contains(&len)
        );
    }
    for suffix in ["+", "/", "!", "é", "\0", " a", &" ".repeat(225)] {
        assert!(credential(format!("{}{suffix}", "-".repeat(32)).as_bytes()).is_none());
    }
}

#[test]
fn a_second_eso_process_invalidates_the_match() {
    let mut pid = None;
    for (name, id) in [("eso64.exe.bak", 1), ("other.exe", 2), ("ESO64.EXE", 3)] {
        let name = name.encode_utf16().chain(Some(0)).collect::<Vec<_>>();
        assert!(observe_process(&mut pid, &name, id).is_some());
    }
    assert_eq!(pid, Some(3));
    let other = "eso.exe".encode_utf16().collect::<Vec<_>>();
    assert!(observe_process(&mut pid, &other, 4).is_none());
}
