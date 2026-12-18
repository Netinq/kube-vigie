use std::{collections::HashMap, time::Duration};

use prometheus::IntGaugeVec;

use crate::{image, kubernetes, kubernetes::RunningImage, registry, version};

pub async fn run(client: kube::Client, is_latest: IntGaugeVec, period: Duration) {
    let http_client = reqwest::Client::new();
    let mut interval = tokio::time::interval(period);

    loop {
        interval.tick().await;

        match kubernetes::list_pods(&client).await {
            Ok(images) => {
                check(&http_client, &images, &is_latest).await;
                tracing::info!(count = images.len(), "Check completed");
            }
            Err(error) => tracing::warn!(%error, "Failed to list pods"),
        }
    }
}

async fn check(client: &reqwest::Client, images: &[RunningImage], is_latest: &IntGaugeVec) {
    let mut cache: HashMap<String, Vec<String>> = HashMap::new();
    let mut results = Vec::new();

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

        results.push((running, parsed.tag, latest));
    }

    // Replace all values at once, so deleted pods disappear
    is_latest.reset();
    for (running, current, latest) in results {
        is_latest
            .with_label_values(&[
                &running.namespace,
                &running.pod,
                &running.container,
                &running.image,
                &current,
                &latest,
            ])
            .set(i64::from(current == latest));
    }
}