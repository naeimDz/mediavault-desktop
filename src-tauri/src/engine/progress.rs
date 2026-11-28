pub fn parse_optional_u64(raw: &str) -> Option<u64> {
    let t = raw.trim();
    if t.is_empty() || t == "NA" || t == "None" {
        return None;
    }
    t.parse::<f64>().ok().filter(|v| *v >= 0.0).map(|v| v as u64)
}

#[derive(Debug, PartialEq, Eq)]
pub struct ProgressFields {
    pub downloaded: u64,
    pub total: Option<u64>,
    pub speed: u64,
}

/// Parses `downloaded|total|total_estimate|speed` (the payload after `MV_PROG|`).
pub fn parse_progress_fields(rest: &str) -> ProgressFields {
    let parts: Vec<&str> = rest.split('|').collect();
    let downloaded = parts
        .first()
        .and_then(|s| parse_optional_u64(s))
        .unwrap_or(0);
    let total = parts
        .get(1)
        .and_then(|s| parse_optional_u64(s))
        .or_else(|| parts.get(2).and_then(|s| parse_optional_u64(s)));
    let speed = parts
        .get(3)
        .and_then(|s| parse_optional_u64(s))
        .unwrap_or(0);
    ProgressFields {
        downloaded,
        total,
        speed,
    }
}

/// Parses `postprocessor|status` (the payload after `MV_POST|`) into a UI stage label.
pub fn parse_post_stage(rest: &str) -> Option<&'static str> {
    let mut it = rest.splitn(2, '|');
    let pp = it.next()?.trim().to_lowercase();
    let status = it.next()?.trim().to_lowercase();
    if status != "started" || pp.contains("movefiles") {
        return None;
    }
    if pp.contains("merger") {
        Some("merging")
    } else {
        Some("processing")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn progress_parsing() {
        assert_eq!(
            parse_progress_fields("1024|NA|2048|512.5"),
            ProgressFields {
                downloaded: 1024,
                total: Some(2048),
                speed: 512
            }
        );
        assert_eq!(
            parse_progress_fields("10|500|900|NA"),
            ProgressFields {
                downloaded: 10,
                total: Some(500),
                speed: 0
            }
        );
        assert_eq!(parse_optional_u64("None"), None);
        assert_eq!(parse_optional_u64("-5"), None);
    }

    #[test]
    fn post_stage_parsing() {
        assert_eq!(parse_post_stage("Merger|started"), Some("merging"));
        assert_eq!(parse_post_stage("ExtractAudio|started"), Some("processing"));
        assert_eq!(parse_post_stage("Merger|finished"), None);
        assert_eq!(parse_post_stage("MoveFiles|started"), None);
        assert_eq!(parse_post_stage("garbage"), None);
    }
}
