use kubevigie::{http, metrics, kubernetes, checker};
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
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
    let http_client = reqwest::Client::new();
    checker::check(&http_client, &images, &is_latest).await;
    http::serve(registry).await?;
    Ok(())
}