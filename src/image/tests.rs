use super::*;

fn check(image: &str, registry: &str, repository: &str, tag: &str) {
    let expected = ImageRef {
        registry: registry.to_string(),
        repository: repository.to_string(),
        tag: tag.to_string(),
    };
    assert_eq!(parse(image), expected, "input: {image}")
}

#[test]
fn official_image_without_tag() {
    check("nginx", "docker.io", "library/nginx", "latest");
}

#[test]
fn docker_hub_user_image() {
    check(
        "grafana/grafana:11.0.0",
        "docker.io",
        "grafana/grafana",
        "11.0.0",
    );
}

#[test]
fn custom_registry() {
    check(
        "quay.io/jetstack/version-checker:v0.12.0",
        "quay.io",
        "jetstack/version-checker",
        "v0.12.0",
    );
}

#[test]
fn registry_with_port() {
    check("localhost:5000/app", "localhost:5000", "app", "latest");
}

#[test]
fn digest_is_ignored() {
    check(
        "nginx:1.27@sha256:abc",
        "docker.io",
        "library/nginx",
        "1.27",
    );
}

#[test]
fn explicit_docker_hub_official_image() {
    check(
        "docker.io/alpine:3.21",
        "docker.io",
        "library/alpine",
        "3.21",
    );
}
