use std::{collections::HashMap, time::Duration};

use prometheus::IntGaugeVec;

use crate::{
    image,
    kubernetes::{self, RunningImage},
    registry::{self, Credentials},
    version,
};

pub async fn run(
    client: kube::Client,
    http_client: reqwest::Client,
    credentials: Vec<Credentials>,
    is_latest: IntGaugeVec,
    period: Duration,
) {
    let mut interval = tokio::time::interval(period);

    loop {
        interval.tick().await;

        match kubernetes::list_pods(&client).await {
            Ok(images) => {
                let checked = check(&http_client, &credentials, &images, &is_latest).await;
                tracing::info!(containers = images.len(), checked, "Check completed");
            }
            Err(error) => tracing::warn!(%error, "Failed to list pods"),
        }
    }
}

/// Returns the number of containers that got a metric.
async fn check(
    client: &reqwest::Client,
    credentials: &[Credentials],
    images: &[RunningImage],
    is_latest: &IntGaugeVec,
) -> usize {
    // One registry call per repository and per round
    let mut cache: HashMap<String, Vec<String>> = HashMap::new();
    let mut results = Vec::new();

    for running in images {
        let parsed = image::parse(&running.image);

        // `latest`, `commit-abc`... cannot be compared: don't ask the registry
        if version::parse(&parsed.tag).is_none() {
            continue;
        }

        let key = format!("{}/{}", parsed.registry, parsed.repository);
        if !cache.contains_key(&key) {
            let tags = match registry::list_tags(
                client,
                &parsed.registry,
                &parsed.repository,
                credentials,
            )
            .await
            {
                Ok(tags) => tags,
                Err(error) => {
                    // `{:#}` prints the whole error chain
                    let error = format!("{error:#}");
                    tracing::warn!(repository = %key, %error, "Failed to list tags");
                    Vec::new()
                }
            };
            cache.insert(key.clone(), tags);
        }

        let Some(latest) = version::latest(&parsed.tag, &cache[&key]) else {
            continue;
        };
        let Some(update_type) = version::update_type(&parsed.tag, &latest) else {
            continue;
        };

        results.push((running, parsed.tag, latest, update_type));
    }

    // Replace all values at once, so deleted pods disappear
    let checked = results.len();
    is_latest.reset();
    for (running, current, latest, update_type) in results {
        is_latest
            .with_label_values(&[
                running.namespace.as_str(),
                &running.pod,
                &running.container,
                running.container_type,
                &running.image,
                &current,
                &latest,
                update_type.as_str(),
            ])
            .set(i64::from(update_type == version::UpdateType::None));
    }

    checked
}
