use serde::Deserialize;

#[derive(Deserialize)]
struct TokenResponse {
    token: String,
}

#[derive(Deserialize)]
struct TagsResponse {
    tags: Vec<String>,
}

pub async fn list_tags(client: &reqwest::Client, repository: &str) -> anyhow::Result<Vec<String>> {
    let token_url = format!(
        "https://auth.docker.io/token?service=registry.docker.io&scope=repository:{repository}:pull"
    );

    let auth: TokenResponse = client
        .get(token_url)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;

    let tags_url = format!("https://registry-1.docker.io/v2/{repository}/tags/list");

    let response: TagsResponse = client
        .get(tags_url)
        .bearer_auth(auth.token)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;

    Ok(response.tags)
}