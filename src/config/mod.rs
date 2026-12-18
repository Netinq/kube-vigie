use std::{env, time::Duration};

use anyhow::Context;

pub struct Config {
    pub check_interval: Duration,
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
    })
}