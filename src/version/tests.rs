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
    let tags: Vec<String> = [
        "8.4.0-alpine",
        "8.12.0-alpine",
        "9.0.0",
        "8.13-alpine",
        "latest",
    ]
    .iter()
    .map(|tag| tag.to_string())
    .collect();

    assert_eq!(
        latest("8.4.0-alpine", &tags),
        Some("8.12.0-alpine".to_string())
    );
    assert_eq!(latest("latest", &tags), None);
}

#[test]
fn update_types() {
    assert_eq!(update_type("8.4.0", "9.0.0"), Some(UpdateType::Major));
    assert_eq!(update_type("v1.58.0", "v1.60.2"), Some(UpdateType::Minor));
    assert_eq!(update_type("v1.13.0", "v1.13.1"), Some(UpdateType::Patch));
    assert_eq!(update_type("17", "19"), Some(UpdateType::Major));
    assert_eq!(update_type("1.2.0", "v1.2.0"), Some(UpdateType::None));
    assert_eq!(update_type("2.0.0", "1.9.9"), Some(UpdateType::None));
    assert_eq!(update_type("latest", "1.0.0"), None);
}

#[test]
fn latest_keeps_the_v_prefix() {
    let tags = vec!["0.160.0".to_string(), "v0.165.0".to_string()];

    assert_eq!(latest("0.159.0", &tags), Some("0.160.0".to_string()));
}
