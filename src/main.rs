use kubevigie::{http, metrics, kubernetes, registry};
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
    kubernetes::list_pods(&client).await?;
    let registry = metrics::create_registry();

    let http_client = reqwest::Client::new();
    let tags = registry::list_tags(&http_client, "library/nginx").await?;
    tracing::info!(count = tags.len(), last = ?tags.last(), "Fetched nginx tags");
    
    http::serve(registry).await?;
    Ok(())
}