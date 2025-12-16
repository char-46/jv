use crate::core::JavaInstallation;

/// Parsed components from a version identifier
#[derive(Debug, Clone, Default)]
pub struct ParsedIdentifier {
    pub vendor: Option<String>,
    pub product: Option<String>,
    pub version: Option<String>,
    pub architecture: Option<String>,
}

/// Normalize vendor names and handle variations
pub fn normalize_vendor_name(vendor: &str) -> String {
    match vendor.to_lowercase().as_str() {
        "eclipse adoptium" | "adoptopenjdk" => "temurin".to_string(),
        "ibm" => {
            // IBM could be IBM J9 or Semeru, need more context
            // For now, just return "ibm"
            vendor.to_string()
        }
        "oracle jdk" | "oracle" => "oracle".to_string(),
        "red hat" | "rhel" => "redhat".to_string(),
        "azul" | "zulu" => "azul".to_string(),
        _ => vendor.to_string(),
    }
}

/// Normalize Java version numbers (1.8 -> 8, 1.7 -> 7, 11.0.12 -> 11, etc.)
pub fn normalize_java_version(version: &str) -> String {
    // Handle versions like 1.8, 1.7, 1.6 (Java 8 and earlier)
    if version.starts_with("1.") && version.len() >= 3
        && let Some(major) = version.get(2..3)
        && major.chars().next().unwrap_or('0').is_ascii_digit() {
        // Extract the major version after 1.
        return major.to_string();
    }

    // For Java 9+ (11.0.12, 17, etc.), extract the major version before the first dot
    if let Some(first_dot) = version.find('.') {
        version[..first_dot].to_string()
    } else {
        version.to_string()
    }
}

/// Parse a hyphen-separated identifier into components
pub fn parse_identifier(identifier: &str) -> ParsedIdentifier {
    let mut result = ParsedIdentifier::default();

    // Remove leading ':' if present (from -V: flag)
    let identifier = identifier.trim_start_matches(':');

    let parts: Vec<&str> = identifier.split('-').collect();

    // Known vendors for quick identification
    let vendors = [
        "temurin", "semeru", "corretto", "openjdk", "oracle", "ibm",
        "adoptopenjdk", "eclipse", "adoptium", "redhat", "azul", "zulu",
        "liberica", "dragonwell", "bisheng", "sapmachine"
    ];

    // Known architectures
    let arches = ["x64", "x86", "aarch64", "arm64", "ppc64le", "s390x"];

    for part in parts {
        let part_lower = part.to_lowercase();

        // Check if it's a known vendor
        if vendors.iter().any(|&v| part_lower.contains(v)) {
            if result.vendor.is_none() {
                result.vendor = Some(normalize_vendor_name(part));
            }
            continue;
        }

        // Check if it's a known architecture
        if arches.contains(&part_lower.as_str()) {
            result.architecture = Some(part.to_string());
            continue;
        }

        // Check if it looks like a version number
        if part.chars().any(|c| c.is_ascii_digit()) {
            // Handle special cases
            let version = normalize_java_version(part);
            if result.version.is_none() {
                result.version = Some(version);
            }
            continue;
        }

        // Otherwise, treat it as a product name
        if result.product.is_none() && !part.is_empty() {
            result.product = Some(part.to_string());
        }
    }

    result
}

/// Check if a string is a compact identifier (contains hyphens and matches patterns)
pub fn is_compact_identifier(input: &str) -> bool {
    input.contains('-') && (input.matches('-').count() >= 2 ||
        input.to_lowercase().contains("temurin") ||
        input.to_lowercase().contains("semeru") ||
        input.to_lowercase().contains("corretto"))
}

/// Generate a compact identifier from a JavaInstallation
pub fn generate_compact_id(installation: &JavaInstallation) -> String {
    // Use array directly to avoid clippy warning
    let parts = [
        installation.vendor.clone(),
        installation.version.clone(),
        installation.architecture.clone(),
    ];
    parts.join("-")
}

/// Generate a display-friendly identifier (e.g., "jv -V:temurin-25-x64")
pub fn generate_display_id(installation: &JavaInstallation) -> String {
    let compact_id = generate_compact_id(installation);
    format!("jv -V:{}", compact_id)
}

/// Match installations against parsed identifier
pub fn match_installations<'a>(
    installations: &'a [JavaInstallation],
    parsed: &ParsedIdentifier,
) -> Vec<&'a JavaInstallation> {
    installations
        .iter()
        .filter(|inst| {
            // Check vendor match
            if let Some(vendor) = &parsed.vendor
                && !inst.vendor.to_lowercase().contains(&vendor.to_lowercase()) {
                return false;
            }

            // Check version match
            if let Some(version) = &parsed.version {
                let normalized_version = normalize_java_version(version);
                let inst_version = normalize_java_version(&inst.version);

                // Check if version matches exactly or by prefix
                if !inst_version.starts_with(&normalized_version) {
                    return false;
                }
            }

            // Check architecture match
            if let Some(arch) = &parsed.architecture
                && inst.architecture.to_lowercase() != arch.to_lowercase() {
                return false;
            }

            // Check product match
            if let Some(product) = &parsed.product
                && !inst.version.to_lowercase().contains(&product.to_lowercase())
                && !inst.vendor.to_lowercase().contains(&product.to_lowercase()) {
                return false;
            }

            true
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_identifier() {
        let parsed = parse_identifier("temurin-25");
        assert_eq!(parsed.vendor, Some("temurin".to_string()));
        assert_eq!(parsed.version, Some("25".to_string()));

        let parsed = parse_identifier("IBM-semeru-25-x64");
        assert_eq!(parsed.vendor, Some("IBM".to_string()));
        assert_eq!(parsed.version, Some("25".to_string()));
        assert_eq!(parsed.architecture, Some("x64".to_string()));
    }

    #[test]
    fn test_normalize_java_version() {
        assert_eq!(normalize_java_version("1.8"), "8");
        assert_eq!(normalize_java_version("1.7.0_321"), "7");
        assert_eq!(normalize_java_version("11.0.12"), "11");
        assert_eq!(normalize_java_version("25"), "25");
    }

    #[test]
    fn test_is_compact_identifier() {
        assert!(is_compact_identifier("temurin-25"));
        assert!(is_compact_identifier("IBM-semeru-25-x64"));
        assert!(!is_compact_identifier("25"));
        assert!(!is_compact_identifier("simple"));
    }
}