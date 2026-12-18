#[derive(Debug, PartialEq)]
pub struct Version {
    pub numbers: Vec<u64>,
    pub suffix: String,
}

/// Size of the jump between the running version and the latest one.
#[derive(Debug, PartialEq, Clone, Copy)]
pub enum UpdateType {
    None,
    Patch,
    Minor,
    Major,
}

impl UpdateType {
    pub fn as_str(self) -> &'static str {
        match self {
            UpdateType::None => "none",
            UpdateType::Patch => "patch",
            UpdateType::Minor => "minor",
            UpdateType::Major => "major",
        }
    }
}

pub fn parse(tag: &str) -> Option<Version> {
    let tag = tag.strip_prefix('v').unwrap_or(tag);
    let (numbers, suffix) = tag.split_once('-').unwrap_or((tag, ""));

    let numbers = numbers
        .split('.')
        .map(|part| part.parse().ok())
        .collect::<Option<Vec<u64>>>()?;

    Some(Version {
        numbers,
        suffix: suffix.to_string(),
    })
}

pub fn latest(current: &str, tags: &[String]) -> Option<String> {
    // `v1.2.0` and `1.2.0` are different tags: propose one that can be deployed as is
    let prefixed = current.starts_with('v');
    let current = parse(current)?;

    tags.iter()
        .filter(|tag| tag.starts_with('v') == prefixed)
        .filter_map(|tag| parse(tag).map(|version| (version, tag)))
        .filter(|(version, _)| version.suffix == current.suffix)
        .filter(|(version, _)| version.numbers.len() == current.numbers.len())
        .max_by(|(a, _), (b, _)| a.numbers.cmp(&b.numbers))
        .map(|(_, tag)| tag.clone())
}

/// Compares numbers, not text: `1.2.0` and `v1.2.0` are the same version,
/// and running something newer than the registry's list is not an update.
pub fn update_type(current: &str, latest: &str) -> Option<UpdateType> {
    let current = parse(current)?.numbers;
    let latest = parse(latest)?.numbers;

    if latest <= current {
        return Some(UpdateType::None);
    }

    let first_difference = current.iter().zip(&latest).position(|(a, b)| a != b);
    Some(match first_difference {
        Some(0) => UpdateType::Major,
        Some(1) => UpdateType::Minor,
        _ => UpdateType::Patch,
    })
}

#[cfg(test)]
mod tests;
