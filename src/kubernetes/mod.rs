use k8s_openapi::api::core::v1::Pod;
use kube::{api::ListParams, Api, Client};

#[derive(Debug)]
pub struct RunningImage {
    pub namespace: String,
    pub pod: String,
    pub container: String,
    pub image: String,
}

pub async fn connect() -> anyhow::Result<Client> {
    let client = Client::try_default().await?;
    let version = client.apiserver_version().await?;
    tracing::info!(version = %version.git_version, "Connected to Kubernetes");
    Ok(client)
}

pub async fn list_pods(client: &Client) -> anyhow::Result<Vec<RunningImage>> {
    let api: Api<Pod> = Api::all(client.clone());
    let mut images = Vec::new();

    for pod in api.list(&ListParams::default()).await? {
        let namespace = pod.metadata.namespace.unwrap_or_default();
        let name = pod.metadata.name.unwrap_or_default();

        let Some(spec) = pod.spec else {
            continue;
        };

        for container in spec.containers {
            images.push(RunningImage {
                namespace: namespace.clone(),
                pod: name.clone(),
                container: container.name,
                image: container.image.unwrap_or_default(),
            });
        }
    }

    Ok(images)
}