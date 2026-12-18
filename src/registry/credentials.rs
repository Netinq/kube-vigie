//! Reads Docker `config.json` files, the content of `kubernetes.io/dockerconfigjson` secrets.

use std::collections::HashMap;

use anyhow::Context;
use base64::{Engine, engine::general_purpose::STANDARD};
use serde::Deserialize;

use super::Credentials;

#[derive(Deserialize)]
struct DockerConfig {
    #[serde(default)]
    auths: HashMap<String, Entry>,
}

#[derive(Deserialize)]
struct Entry {
    username: Option<String>,
    password: Option<String>,
    /// base64 of `username:password`
    auth: Option<String>,
}

pub fn parse_docker_config(json: &str) -> anyhow::Result<Vec<Credentials>> {
    let config: DockerConfig = serde_json::from_str(json).context("invalid Docker config")?;
    let mut credentials = Vec::new();

    for (key, entry) in config.auths {
        let pair = match (entry.username, entry.password, entry.auth) {
            (Some(username), Some(password), _) => Some((username, password)),
            (_, _, Some(auth)) => decode(&auth),
            _ => None,
        };
        if let Some((username, password)) = pair {
            credentials.push(Credentials {
                host: normalize_host(&key),
                username,
                password,
            });
        }
    }

    Ok(credentials)
}

fn decode(auth: &str) -> Option<(String, String)> {
    let text = String::from_utf8(STANDARD.decode(auth).ok()?).ok()?;
    let (username, password) = text.split_once(':')?;
    Some((username.to_string(), password.to_string()))
}

/// `https://index.docker.io/v1/` and friends all mean `docker.io`.
fn normalize_host(key: &str) -> String {
    let host = key
        .trim_start_matches("https://")
        .split('/')
        .next()
        .unwrap_or_default();

    match host {
        "index.docker.io" | "registry-1.docker.io" => "docker.io".to_string(),
        other => other.to_string(),
    }
}
