use kubevigie::{http, metrics};

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let registry = metrics::create_registry();
    http::serve(registry).await
}