use std::collections::HashMap;

use prometheus::IntGaugeVec;

use crate::{image, kubernetes::RunningImage, registry, version};

pub async fn check(client: &reqwest::Client, images: &[RunningImage], is_latest: &IntGaugeVec) {
    let mut cache: HashMap<String, Vec<String>> = HashMap::new();

    for running in images {
        let parsed = image::parse(&running.image);
        if parsed.registry != "docker.io" {
            continue;
        }

        if !cache.contains_key(&parsed.repository) {
            let tags = match registry::list_tags(client, &parsed.repository).await {
                Ok(tags) => tags,
                Err(error) => {
                    tracing::warn!(repository = %parsed.repository, %error, "Failed to list tags");
                    Vec::new()
                }
            };
            cache.insert(parsed.repository.clone(), tags);
        }

        let Some(latest) = version::latest(&parsed.tag, &cache[&parsed.repository]) else {
            continue;
        };

        is_latest
            .with_label_values(&[
                &running.namespace,
                &running.pod,
                &running.container,
                &running.image,
                &parsed.tag,
                &latest,
            ])
            .set(i64::from(parsed.tag == latest));
    }
}