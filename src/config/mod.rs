use std::{env, time::Duration};

use anyhow::Context;

use crate::registry::{self, Credentials};

pub struct Config {
    pub check_interval: Duration,
    pub credentials: Vec<Credentials>,
    pub listen_address: String,
}

pub fn load() -> anyhow::Result<Config> {
    let seconds: u64 = match env::var("CHECK_INTERVAL_SECONDS") {
        Ok(value) => value
            .parse()
            .context("CHECK_INTERVAL_SECONDS must be a positive number")?,
        Err(_) => 1800,
    };

    anyhow::ensure!(seconds > 0, "CHECK_INTERVAL_SECONDS must be greater than 0");

    Ok(Config {
        check_interval: Duration::from_secs(seconds),
        credentials: load_credentials()?,
        listen_address: env::var("LISTEN_ADDRESS").unwrap_or_else(|_| "0.0.0.0:8080".to_string()),
    })
}

/// Credentials come from Docker config files (`REGISTRY_AUTH_FILES`, comma separated)
/// and/or from one registry described by three variables, handy for local runs.
fn load_credentials() -> anyhow::Result<Vec<Credentials>> {
    let read = |name: &str| env::var(name).ok().filter(|value| !value.is_empty());
    let mut credentials = Vec::new();

    match (
        read("REGISTRY_HOST"),
        read("REGISTRY_USERNAME"),
        read("REGISTRY_PASSWORD"),
    ) {
        (None, None, None) => {}
        (Some(host), Some(username), Some(password)) => credentials.push(Credentials {
            host,
            username,
            password,
        }),
        _ => anyhow::bail!(
            "REGISTRY_HOST, REGISTRY_USERNAME and REGISTRY_PASSWORD must be set together"
        ),
    }

    for path in read("REGISTRY_AUTH_FILES")
        .iter()
        .flat_map(|list| list.split(','))
    {
        let json = std::fs::read_to_string(path).with_context(|| format!("cannot read {path}"))?;
        credentials.extend(registry::parse_docker_config(&json)?);
    }

    Ok(credentials)
}
