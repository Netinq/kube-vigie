use axum::{Router, extract::State, routing::get};
use prometheus::{Registry, TextEncoder};

pub async fn serve(registry: Registry, address: &str) -> std::io::Result<()> {
    let app = Router::new()
        .route("/metrics", get(handler))
        .with_state(registry);
    let listener = tokio::net::TcpListener::bind(address).await?;
    axum::serve(listener, app).await
}

async fn handler(State(registry): State<Registry>) -> String {
    TextEncoder::new()
        .encode_to_string(&registry.gather())
        .expect("failed to encode metrics")
}
