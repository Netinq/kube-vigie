#[derive(Debug, PartialEq)]
pub struct Version {
    pub numbers: Vec<u64>,
    pub suffix: String,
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
    let current = parse(current)?;

    tags.iter()
        .filter_map(|tag| parse(tag).map(|version| (version, tag)))
        .filter(|(version, _)| version.suffix == current.suffix)
        .filter(|(version, _)| version.numbers.len() == current.numbers.len())
        .max_by(|(a, _), (b, _)| a.numbers.cmp(&b.numbers))
        .map(|(_, tag)| tag.clone())
}

#[cfg(test)]
mod tests;