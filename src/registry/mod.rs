//! Minimal client for the OCI / Docker Registry v2 "list tags" endpoint.

use std::collections::HashMap;

use anyhow::{Context, bail};
use reqwest::{
    Client, RequestBuilder, Response, StatusCode, Url,
    header::{LINK, WWW_AUTHENTICATE},
};
use serde::Deserialize;

/// Safety net against a registry that paginates forever.
const MAX_PAGES: usize = 1000;

mod credentials;

pub use credentials::parse_docker_config;

/// Credentials of a private registry. They are only sent to `host`
/// and to the token service that this host points to.
pub struct Credentials {
    pub host: String,
    pub username: String,
    pub password: String,
}

enum Auth {
    Anonymous,
    Bearer(String),
    Basic,
}

#[derive(Deserialize)]
struct TokenResponse {
    token: Option<String>,
    access_token: Option<String>,
}

#[derive(Deserialize)]
struct TagsResponse {
    tags: Option<Vec<String>>,
}

pub async fn list_tags(
    client: &Client,
    registry: &str,
    repository: &str,
    credentials: &[Credentials],
) -> anyhow::Result<Vec<String>> {
    // Docker Hub's API lives on another host
    let host = match registry {
        "docker.io" => "registry-1.docker.io",
        other => other,
    };
    let credentials = credentials
        .iter()
        .find(|credentials| credentials.host == registry);

    let mut url = Url::parse(&format!("https://{host}/v2/{repository}/tags/list?n=1000"))?;
    let mut auth = Auth::Anonymous;
    let mut tags = Vec::new();

    for _ in 0..MAX_PAGES {
        let mut response = authorize(client.get(url.clone()), &auth, credentials)
            .send()
            .await?;

        // 401 tells us how to authenticate: do it, then retry once
        if response.status() == StatusCode::UNAUTHORIZED {
            auth = authenticate(client, &response, credentials).await?;
            response = authorize(client.get(url.clone()), &auth, credentials)
                .send()
                .await?;
        }

        let response = response.error_for_status()?;
        let next = next_page(&response);
        let body: TagsResponse = response.json().await?;
        tags.extend(body.tags.unwrap_or_default());

        let Some(next) = next else {
            return Ok(tags);
        };
        let next = url.join(&next)?;
        // Never follow a page to another host with our credentials
        if next.host_str() != url.host_str() || next.scheme() != "https" {
            bail!("pagination link points to another host");
        }
        url = next;
    }

    bail!("more than {MAX_PAGES} pages of tags")
}

fn authorize(
    request: RequestBuilder,
    auth: &Auth,
    credentials: Option<&Credentials>,
) -> RequestBuilder {
    match (auth, credentials) {
        (Auth::Bearer(token), _) => request.bearer_auth(token),
        (Auth::Basic, Some(credentials)) => {
            request.basic_auth(&credentials.username, Some(&credentials.password))
        }
        _ => request,
    }
}

async fn authenticate(
    client: &Client,
    response: &Response,
    credentials: Option<&Credentials>,
) -> anyhow::Result<Auth> {
    let header = response
        .headers()
        .get(WWW_AUTHENTICATE)
        .context("missing WWW-Authenticate header")?
        .to_str()?;

    if header.starts_with("Basic") {
        if credentials.is_none() {
            bail!("registry requires credentials");
        }
        return Ok(Auth::Basic);
    }

    let mut params = parse_bearer_challenge(header).context("unsupported authentication scheme")?;
    let realm = params.remove("realm").context("missing realm")?;
    if !realm.starts_with("https://") {
        bail!("token service is not using HTTPS");
    }

    let mut request = client.get(realm).query(&params);
    if let Some(credentials) = credentials {
        request = request.basic_auth(&credentials.username, Some(&credentials.password));
    }
    let body: TokenResponse = request.send().await?.error_for_status()?.json().await?;

    body.token
        .or(body.access_token)
        .map(Auth::Bearer)
        .context("token service returned no token")
}

/// Parses `Bearer realm="...",service="...",scope="repository:x:pull,push"`.
fn parse_bearer_challenge(header: &str) -> Option<HashMap<&str, &str>> {
    let mut rest = header.strip_prefix("Bearer ")?;
    let mut params = HashMap::new();

    // Values are quoted and may contain commas, so split on quotes
    while let Some((key, value_and_rest)) = rest.split_once("=\"") {
        let (value, remaining) = value_and_rest.split_once('"')?;
        params.insert(key.trim_start_matches([',', ' ']), value);
        rest = remaining;
    }

    Some(params)
}

fn next_page(response: &Response) -> Option<String> {
    let header = response.headers().get(LINK)?.to_str().ok()?;
    parse_next_link(header)
}

/// Parses `</v2/x/tags/list?last=y&n=100>; rel="next"`.
fn parse_next_link(header: &str) -> Option<String> {
    let (target, params) = header.strip_prefix('<')?.split_once('>')?;
    params.contains("rel=\"next\"").then(|| target.to_string())
}

#[cfg(test)]
mod tests;
