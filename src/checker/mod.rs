use std::{collections::HashMap, time::Duration};

use futures::stream::{self, StreamExt};
use prometheus::IntGaugeVec;

use crate::{
    image::{self, ImageRef},
    kubernetes::{self, RunningImage},
    registry::{self, Credentials},
    version,
};

/// Repositories queried at the same time. Higher risks being rate limited.
const PARALLEL_REQUESTS: usize = 10;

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
    let tags_by_repository = fetch_tags(client, credentials, images).await;
    let mut results = Vec::new();

    for running in images {
        let parsed = image::parse(&running.image);

        // `latest`, `commit-abc`... cannot be compared: don't ask the registry
        if version::parse(&parsed.tag).is_none() {
            continue;
        }

        let tags = &tags_by_repository[&repository_key(&parsed)];
        let Some(latest) = version::latest(&parsed.tag, tags) else {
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

fn repository_key(image: &ImageRef) -> String {
    format!("{}/{}", image.registry, image.repository)
}

/// Lists the tags of every repository to check, each one only once.
async fn fetch_tags(
    client: &reqwest::Client,
    credentials: &[Credentials],
    images: &[RunningImage],
) -> HashMap<String, Vec<String>> {
    // A map keeps one entry per repository, whatever the number of containers.
    // `latest`, `commit-abc`... cannot be compared: don't ask the registry
    let repositories: HashMap<String, ImageRef> = images
        .iter()
        .map(|running| image::parse(&running.image))
        .filter(|parsed| version::parse(&parsed.tag).is_some())
        .map(|parsed| (repository_key(&parsed), parsed))
        .collect();

    stream::iter(repositories)
        .map(|(key, parsed)| async move {
            let tags =
                registry::list_tags(client, &parsed.registry, &parsed.repository, credentials)
                    .await
                    .unwrap_or_else(|error| {
                        // `{:#}` prints the whole error chain
                        let error = format!("{error:#}");
                        tracing::warn!(repository = %key, %error, "Failed to list tags");
                        Vec::new()
                    });
            (key, tags)
        })
        .buffer_unordered(PARALLEL_REQUESTS)
        .collect()
        .await
}
