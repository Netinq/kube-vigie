use std::time::Duration;

use kubevigie::{checker, config, http, kubernetes, metrics};
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();

    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let config = config::load()?;
    let client = kubernetes::connect().await?;

    // Without a timeout, one silent registry would freeze the whole loop
    let http_client = reqwest::Client::builder()
        .user_agent(concat!("kubevigie/", env!("CARGO_PKG_VERSION")))
        .timeout(Duration::from_secs(30))
        .build()?;

    let (registry, is_latest) = metrics::create_registry();
    tokio::spawn(checker::run(
        client,
        http_client,
        config.credentials,
        is_latest,
        config.check_interval,
    ));

    http::serve(registry, &config.listen_address).await?;
    Ok(())
}
