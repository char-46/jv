use serde::{Deserialize, Serialize};

/// Raw configuration structure for storing unexpanded paths
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct RawJavaConfig {
    /// Raw target link path (may contain environment variables and relative paths)
    pub target_link_path: Option<String>,
    /// Raw search paths (may contain environment variables and relative paths)
    pub search_paths: Option<Vec<String>>,
    /// Currently selected version (if any)
    pub current_version: Option<String>,
    /// Preferred vendors
    pub preferred_vendors: Option<Vec<String>>,
}