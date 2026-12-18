#[derive(Debug, PartialEq)]
pub struct ImageRef {
    pub registry: String,
    pub repository: String,
    pub tag: String,
}

pub fn parse(image: &str) -> ImageRef {
    let name = image.split_once('@').map_or(image, |(name, _digest)| name);
    let (name, tag) = match name.rsplit_once(':') {
        Some((left, right)) if !right.contains('/') => (left, right),
        _ => (name, "latest"),
    };

    let (registry, repository) = match name.split_once('/') {
        Some((host, rest)) if host.contains('.') || host.contains(':') || host == "localhost" => {
            (host, rest.to_string())
        }
        Some(_) => ("docker.io", name.to_string()),
        None => ("docker.io", format!("library/{name}")),
    };

    // Official images live under `library/`, even when `docker.io/` is written
    let repository = if registry == "docker.io" && !repository.contains('/') {
        format!("library/{repository}")
    } else {
        repository
    };

    ImageRef {
        registry: registry.to_string(),
        repository,
        tag: tag.to_string(),
    }
}

#[cfg(test)]
mod tests;
