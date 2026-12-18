use super::*;

#[test]
fn full_version_with_prefix() {
    let version = parse("v1.37.1").unwrap();
    assert_eq!(version.numbers, vec![1, 37, 1]);
    assert_eq!(version.suffix, "");
}

#[test]
fn version_with_variant() {
    let version = parse("8.12.0-alpine3.23").unwrap();
    assert_eq!(version.numbers, vec![8, 12, 0]);
    assert_eq!(version.suffix, "alpine3.23");
}

#[test]
fn not_a_version() {
    assert_eq!(parse("latest"), None);
    assert_eq!(parse("commit-bc8f28ac"), None);
}

#[test]
fn latest_keeps_the_same_shape() {
    let tags: Vec<String> = ["8.4.0-alpine", "8.12.0-alpine", "9.0.0", "8.13-alpine", "latest"]
        .iter()
        .map(|tag| tag.to_string())
        .collect();

    assert_eq!(latest("8.4.0-alpine", &tags), Some("8.12.0-alpine".to_string()));
    assert_eq!(latest("latest", &tags), None);
}