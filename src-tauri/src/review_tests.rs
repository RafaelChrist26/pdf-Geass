use super::review::*;
#[test]
fn candidate_preview_does_not_disclose_matches() {
    let n = "0".repeat(16);
    let sample=format!("NIK {n}; NPWP 00.000.000.0-000.000; rekening 00000000; telepon +62 000 000 000; mail unit@example.invalid");
    let report = pattern_counts(&sample);
    for label in ["NIK", "NPWP", "rekening", "telepon", "email"] {
        assert!(report
            .iter()
            .any(|(kind, count)| *kind == label && *count >= 1));
    }
}
#[test]
fn search_is_bounded_and_does_not_accept_empty_matches() {
    assert!(expression("a*").is_err());
    assert!(expression("[").is_err());
    assert!(expression(&"a".repeat(257)).is_err());
    assert_eq!(
        expression("(?i)le[a]f")
            .unwrap()
            .find_iter("leaf LEAF")
            .count(),
        2
    );
}
