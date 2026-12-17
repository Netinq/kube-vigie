use k8s_openapi::api::core::v1::Pod;
use kube::{api::ListParams, Api, Client};

pub async fn connect() -> anyhow::Result<Client> {
    let client = Client::try_default().await?;
    let version = client.apiserver_version().await?;
    tracing::info!(version = %version.git_version, "Connected to Kubernetes");
    Ok(client)
}

pub async fn list_pods(client: &Client) -> anyhow::Result<()> {
    let api: Api<Pod> = Api::all(client.clone());

    for pod in api.list(&ListParams::default()).await? {
        let namespace = pod.metadata.namespace.unwrap_or_default();
        let name = pod.metadata.name.unwrap_or_default();

        let Some(spec) = pod.spec else {
            continue;
        };

        for container in spec.containers {
            let image = container.image.unwrap_or_default();
            tracing::info!(%namespace, pod = %name, %image, "Found container");
        }
    }

    Ok(())
}