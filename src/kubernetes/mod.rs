use k8s_openapi::api::core::v1::Pod;
use kube::{Api, Client, api::ListParams};

#[derive(Debug)]
pub struct RunningImage {
    pub namespace: String,
    pub pod: String,
    pub container: String,
    /// `app` or `init`
    pub container_type: &'static str,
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

        let init = spec.init_containers.unwrap_or_default();
        let containers = spec
            .containers
            .into_iter()
            .map(|container| ("app", container))
            .chain(init.into_iter().map(|container| ("init", container)));

        for (container_type, container) in containers {
            images.push(RunningImage {
                namespace: namespace.clone(),
                pod: name.clone(),
                container: container.name,
                container_type,
                image: container.image.unwrap_or_default(),
            });
        }
    }

    Ok(images)
}
