use super::*;

#[test]
fn challenge_with_commas_inside_a_value() {
    let params = parse_bearer_challenge(
        r#"Bearer realm="https://auth.example/token",service="registry",scope="repository:a/b:pull,push""#,
    )
    .unwrap();

    assert_eq!(params["realm"], "https://auth.example/token");
    assert_eq!(params["service"], "registry");
    assert_eq!(params["scope"], "repository:a/b:pull,push");
}

#[test]
fn next_link() {
    assert_eq!(
        parse_next_link(r#"</v2/a/tags/list?last=1.0&n=100>; rel="next""#),
        Some("/v2/a/tags/list?last=1.0&n=100".to_string())
    );
    assert_eq!(parse_next_link(r#"</x>; rel="prev""#), None);
}

#[test]
fn docker_config_file() {
    // "user:secret" in base64
    let json = r#"{"auths":{"https://index.docker.io/v1/":{"auth":"dXNlcjpzZWNyZXQ="}}}"#;
    let credentials = parse_docker_config(json).unwrap();

    assert_eq!(credentials[0].host, "docker.io");
    assert_eq!(credentials[0].username, "user");
    assert_eq!(credentials[0].password, "secret");
}
