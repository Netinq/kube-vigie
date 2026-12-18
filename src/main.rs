use std::time::Duration;
use kubevigie::{http, metrics, kubernetes, checker, config};
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();
    let config = config::load()?;

    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_|
            EnvFilter::new("info")),
        )
        .init();
    let client = kubernetes::connect().await?;

    let images = kubernetes::list_pods(&client).await?;
    tracing::info!(count = images.len(), "Listed running images");

    let (registry, is_latest) = metrics::create_registry();
    tokio::spawn(checker::run(client, is_latest, config.check_interval));

    http::serve(registry).await?;
    Ok(())
}