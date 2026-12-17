use prometheus::{IntGaugeVec, Opts, Registry};

pub fn create_registry() -> Registry {
    let registry = Registry::new();

    let is_latest = IntGaugeVec::new(
        Opts::new("kubevigie_is_latest_version", "1 if the image is up to date"),
        &["namespace", "image"],
    )
        .expect("invalid metric");

    registry
        .register(Box::new(is_latest.clone()))
        .expect("metric already registered");

    is_latest.with_label_values(&["demo", "nginx"]).set(1);

    registry
}