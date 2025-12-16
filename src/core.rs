use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Represents a Java installation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JavaInstallation {
    /// Java version (e.g., "17.0.2")
    pub version: String,
    /// JVM vendor (e.g., "openjdk", "ibm", "semeru", "openj9")
    pub vendor: String,
    /// Architecture (e.g., "x64", "x86")
    pub architecture: String,
    /// Full path to JDK installation
    pub path: PathBuf,
    /// JAVA_HOME value for this installation
    pub java_home: PathBuf,
    /// Path to bin directory
    pub bin_path: PathBuf,
    /// Whether this is the currently active version
    pub is_default: bool,
}

impl JavaInstallation {
    /// Generate a compact identifier for this installation
    pub fn compact_identifier(&self) -> String {
        crate::identifier::generate_compact_id(self)
    }

    /// Generate a display-friendly identifier
    pub fn display_id(&self) -> String {
        crate::identifier::generate_display_id(self)
    }
}

/// Configuration for jv
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JavaConfig {
    /// List of discovered Java installations
    pub installations: Vec<JavaInstallation>,
    /// Path where the symbolic link will be created
    pub target_link_path: PathBuf,
    /// Currently selected version (if any)
    pub current_version: Option<String>,
    /// Additional paths to search for Java installations
    pub search_paths: Vec<PathBuf>,
    /// Preferred vendors (affects selection when multiple versions exist)
    pub preferred_vendors: Vec<String>,
}

/// JVM vendor configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JvmVendor {
    /// Internal vendor name
    pub name: String,
    /// Display name for user
    pub display_name: String,
    /// Search patterns for this vendor
    pub search_patterns: Vec<String>,
    /// Registry keys for Windows (if applicable)
    #[serde(default)]
    pub registry_keys: Vec<String>,
}
