use prometheus::{IntGaugeVec, Opts, Registry};

pub fn create_registry() -> (Registry, IntGaugeVec) {
    let registry = Registry::new();

    let is_latest = IntGaugeVec::new(
        Opts::new(
            "kubevigie_is_latest_version",
            "1 if the image is up to date",
        ),
        &[
            "namespace",
            "pod",
            "container",
            "container_type",
            "image",
            "current_version",
            "latest_version",
            "update_type",
        ],
    )
    .expect("invalid metric");

    registry
        .register(Box::new(is_latest.clone()))
        .expect("metric already registered");

    (registry, is_latest)
}
