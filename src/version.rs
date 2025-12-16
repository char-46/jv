// Version parsing and comparison utilities
use crate::error::VersionResult;
use semver::Version;
use std::cmp::Ordering;

/// Parse Java version string, handling various formats
pub fn parse_java_version(version: &str) -> VersionResult<Version> {
    // Remove "1." prefix for Java 8 and below
    let cleaned = normalize_java_version(version);

    // Remove any non-numeric suffixes
    let cleaned = cleaned.split('-').next().unwrap_or(&cleaned);
    let cleaned = cleaned.split('_').next().unwrap_or(cleaned);

    // Parse using semver
    let mut version_parts: Vec<u64> = cleaned.split('.').filter_map(|s| s.parse().ok()).collect();

    // Ensure we have at least major, minor, patch
    while version_parts.len() < 3 {
        version_parts.push(0);
    }

    Ok(Version::new(
        version_parts[0],
        version_parts[1],
        version_parts[2],
    ))
}

/// Compare two Java version strings
pub fn compare_versions(v1: &str, v2: &str) -> Ordering {
    let ver1 = parse_java_version(v1).unwrap_or_else(|_| Version::new(0, 0, 0));
    let ver2 = parse_java_version(v2).unwrap_or_else(|_| Version::new(0, 0, 0));
    ver1.cmp(&ver2)
}

/// Check if version1 is newer than version2
pub fn is_newer(v1: &str, v2: &str) -> bool {
    compare_versions(v1, v2) == Ordering::Greater
}

/// Extract major version from version string
pub fn get_major_version(version: &str) -> String {
    version.split('.').next().unwrap_or(version).to_string()
}

/// Extract major version from java -version output
pub fn extract_major_version_from_output(version_str: &str) -> String {
    // Extract version number from quotes
    if let Some(start) = version_str.find('"')
        && let Some(end) = version_str[start+1..].find('"') {
        let version_str = &version_str[start+1..start+1+end];
        // Remove leading "1." for Java 8 and earlier
        if let Some(stripped) = version_str.strip_prefix("1.") {
            return if let Some(second_dot) = stripped.find('.') {
                stripped[..second_dot].to_string()
            } else {
                stripped.to_string()
            }
        }
        // Extract major version for newer versions
        return if let Some(first_dot) = version_str.find('.') {
            version_str[..first_dot].to_string()
        } else {
            version_str.to_string()
        }
    }
    "unknown".to_string()
}

/// Normalize Java version string (remove 1. prefix for Java 8 and earlier)
pub fn normalize_java_version(version: &str) -> String {
    if let Some(stripped) = version.strip_prefix("1.") {
        if let Some(second_dot) = stripped.find('.') {
            stripped[..second_dot].to_string()
        } else {
            stripped.to_string()
        }
    } else {
        version.to_string()
    }
}
