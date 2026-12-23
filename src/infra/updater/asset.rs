use std::io::Read;

use sha2::{Digest, Sha256};

use crate::error::{KarakuriError, Result};

const REPO: &str = "https://github.com/Praveensenpai/karakuri";
const REPO_API: &str = "https://api.github.com/repos/Praveensenpai/karakuri";

pub fn latest_tag() -> Result<String> {
    let url = format!("{REPO_API}/releases/latest");
    let body = ureq::get(&url)
        .set("Accept", "application/vnd.github+json")
        .set(
            "User-Agent",
            concat!("karakuri/", env!("CARGO_PKG_VERSION")),
        )
        .call()
        .map_err(|e| KarakuriError::Network {
            url: url.clone(),
            message: e.to_string(),
        })?
        .into_string()
        .map_err(|e| KarakuriError::Network {
            url: url.clone(),
            message: e.to_string(),
        })?;

    parse_tag_name(&body).ok_or_else(|| KarakuriError::Network {
        url,
        message: "could not parse tag_name from release JSON".to_string(),
    })
}

/// Returns true only when `latest` is strictly greater than `current`
/// according to `major.minor.patch` numeric semver ordering.
pub fn is_newer_version(current: &str, latest: &str) -> bool {
    match (parse_semver(current), parse_semver(latest)) {
        (Some(cur), Some(lat)) => lat > cur,
        _ => false,
    }
}

fn parse_semver(raw: &str) -> Option<(u64, u64, u64)> {
    let core = raw.trim().trim_start_matches('v').split('-').next()?;
    let mut parts = core.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next().unwrap_or("0").parse().ok()?;
    let patch = parts.next().unwrap_or("0").parse().ok()?;
    if parts.next().is_some() {
        return None;
    }
    Some((major, minor, patch))
}

/// Extracts `tag_name` from a GitHub release JSON payload without a JSON
/// dependency. Returns `None` when the field is missing or empty.
fn parse_tag_name(json: &str) -> Option<String> {
    let mut rest = json;
    while let Some(pos) = rest.find("\"tag_name\"") {
        let after_key = rest[pos + "\"tag_name\"".len()..].trim_start();
        if let Some(after_colon) = after_key.strip_prefix(':') {
            let after_ws = after_colon.trim_start();
            if let Some(tag) = parse_json_string(after_ws) {
                return (!tag.is_empty()).then_some(tag);
            }
            return None;
        }
        rest = after_key;
    }
    None
}

fn parse_json_string(input: &str) -> Option<String> {
    let chars = input.strip_prefix('"')?;
    let mut out = String::new();
    let mut escaped = false;
    for ch in chars.chars() {
        if escaped {
            out.push(ch);
            escaped = false;
            continue;
        }
        if ch == '\\' {
            escaped = true;
            continue;
        }
        if ch == '"' {
            return Some(out);
        }
        out.push(ch);
    }
    None
}

pub fn asset_name() -> Result<String> {
    let os = std::env::consts::OS;
    let arch = std::env::consts::ARCH;
    Ok(format!("karakuri-{arch}-{os}.tar.gz"))
}

pub fn download(tag: &str, asset: &str) -> Result<Vec<u8>> {
    let url = format!("{REPO}/releases/download/{tag}/{asset}");
    let mut bytes = Vec::new();
    ureq::get(&url)
        .call()
        .map_err(|e| KarakuriError::Network {
            url: url.clone(),
            message: e.to_string(),
        })?
        .into_reader()
        .read_to_end(&mut bytes)
        .map_err(|e| KarakuriError::Network {
            url,
            message: e.to_string(),
        })?;
    Ok(bytes)
}

/// Fetch `<asset>.sha256` and verify `archive` against it.
pub fn verify(tag: &str, asset: &str, archive: &[u8]) -> Result<()> {
    let url = format!("{REPO}/releases/download/{tag}/{asset}.sha256");
    let manifest = ureq::get(&url)
        .call()
        .map_err(|e| KarakuriError::Network {
            url: url.clone(),
            message: e.to_string(),
        })?
        .into_string()
        .map_err(|e| KarakuriError::Network {
            url,
            message: e.to_string(),
        })?;

    let expected = manifest
        .split_whitespace()
        .next()
        .map(str::to_ascii_lowercase)
        .ok_or_else(|| KarakuriError::ChecksumMismatch {
            artifact: asset.to_string(),
            expected: "<empty>".to_string(),
            actual: String::new(),
        })?;

    check_checksum(asset, &expected, archive)
}

/// Pure checksum comparison, split out so it is testable without network.
pub fn check_checksum(artifact: &str, expected: &str, archive: &[u8]) -> Result<()> {
    let actual = hex(&Sha256::digest(archive));
    if actual != expected {
        return Err(KarakuriError::ChecksumMismatch {
            artifact: artifact.to_string(),
            expected: expected.to_string(),
            actual,
        });
    }
    Ok(())
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_tag_name_extracts_release_tag() {
        let json = r#"{"url":"https://api.github.com/...","tag_name":"v0.8.10","name":"v0.8.10"}"#;
        assert_eq!(parse_tag_name(json).as_deref(), Some("v0.8.10"));
    }

    #[test]
    fn test_parse_tag_name_tolerates_whitespace() {
        let json = "{ \"tag_name\" :  \"v1.2.3\" }";
        assert_eq!(parse_tag_name(json).as_deref(), Some("v1.2.3"));
    }

    #[test]
    fn test_parse_tag_name_rejects_missing_or_empty() {
        assert_eq!(parse_tag_name(r#"{"name":"v1.0.0"}"#), None);
        assert_eq!(parse_tag_name(r#"{"tag_name":""}"#), None);
    }

    #[test]
    fn test_parse_tag_name_skips_non_key_mentions() {
        let json = r#"{"body":"mentions \"tag_name\"","tag_name":"v0.9.0"}"#;
        assert_eq!(parse_tag_name(json).as_deref(), Some("v0.9.0"));
    }

    #[test]
    fn test_is_newer_version_compares_semver() {
        assert!(is_newer_version("0.8.10", "0.8.11"));
        assert!(is_newer_version("v0.8.10", "v0.9.0"));
        assert!(is_newer_version("0.9.9", "1.0.0"));
        assert!(!is_newer_version("0.8.11", "0.8.11"));
        assert!(!is_newer_version("0.8.11", "0.8.10"));
        assert!(!is_newer_version("0.8.11", "invalid"));
    }

    #[test]
    fn test_asset_name_has_tarball_suffix() {
        let name = asset_name().expect("asset name must resolve on supported hosts");
        assert!(name.starts_with("karakuri-"));
        assert!(name.ends_with(".tar.gz"));
    }

    #[test]
    fn test_check_checksum_accepts_matching_digest() {
        // sha256 of the empty input.
        let empty_digest = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
        assert!(check_checksum("empty.tar.gz", empty_digest, &[]).is_ok());
    }

    #[test]
    fn test_check_checksum_rejects_mismatch() {
        let err = check_checksum("bad.tar.gz", "deadbeef", b"payload")
            .expect_err("mismatched digest must fail");
        assert!(matches!(err, KarakuriError::ChecksumMismatch { .. }));
    }
}
