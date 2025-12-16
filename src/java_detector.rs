use crate::core::JavaInstallation;
use crate::paths::*;
use crate::version::normalize_java_version;
use anyhow::Result;
use log::{debug, info};
use regex::Regex;
use std::path::PathBuf;
use walkdir::WalkDir;

/// Java installation detector
pub struct JavaDetector {
    pub search_paths: Vec<PathBuf>,
}

impl JavaDetector {
    /// Create a new Java detector with additional search paths
    pub fn new(additional_paths: Vec<PathBuf>) -> Self {
        let mut search_paths = Vec::new();

        // Add common paths
        search_paths.extend(get_common_java_paths());

        // Add environment paths
        search_paths.extend(get_env_java_paths());

        // Add PATH-derived paths
        search_paths.extend(get_java_paths_from_path_env());

        // Add user-provided paths
        search_paths.extend(additional_paths);

        // Remove duplicates
        search_paths.sort();
        search_paths.dedup();

        Self { search_paths }
    }

    /// Detect all Java installations
    pub async fn detect_all(&self) -> Result<Vec<JavaInstallation>> {
        let mut installations = Vec::new();

        // Scan file system
        installations.extend(self.scan_file_system().await?);

        // Scan Windows registry
        #[cfg(windows)]
        {
            installations.extend(self.scan_windows_registry().await?);
        }

        // Detect current active version
        self.detect_current_version(&mut installations);

        // Remove duplicates based on java_home path
        installations.sort_by(|a, b| {
            a.java_home.cmp(&b.java_home)
        });
        installations.dedup_by(|a, b| a.java_home == b.java_home);

        // Sort installations (newest first)
        installations.sort_by(|a, b| {
            b.version
                .cmp(&a.version)
                .then_with(|| a.vendor.cmp(&b.vendor))
        });

        info!("Detected {} Java installations", installations.len());
        Ok(installations)
    }

    /// Scan file system for Java installations
    async fn scan_file_system(&self) -> Result<Vec<JavaInstallation>> {
        let mut installations = Vec::new();

        for search_path in &self.search_paths {
            if !search_path.exists() {
                debug!("Search path does not exist: {}", search_path.display());
                continue;
            }

            debug!("Scanning path: {}", search_path.display());

            // Use WalkDir to recursively scan
            let entries = WalkDir::new(search_path)
                .max_depth(2)
                .into_iter()
                .filter_map(|e| e.ok())
                .filter(|e| {
                    // Check all subdirectories - we'll validate them by looking for Java binaries
                    e.file_type().is_dir()
                });

            for entry in entries {
                let path = entry.path();

                // Check if this looks like a Java installation
                if looks_like_java_installation(path)
                    && let Some(installation) = JavaInstallation::from_path(path.to_path_buf()) {
                        debug!(
                            "Found Java installation: {} {}",
                            installation.version, installation.vendor
                        );
                        installations.push(installation);
                    }
            }
        }

        Ok(installations)
    }

    /// Scan Windows registry for Java installations
    #[cfg(windows)]
    async fn scan_windows_registry(&self) -> Result<Vec<JavaInstallation>> {
        use winreg::RegKey;
        use winreg::enums::*;

        let mut installations = Vec::new();

        // Open JavaSoft registry key
        let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);

        // JDK registry paths
        let jdk_paths = [
            r"SOFTWARE\JavaSoft\JDK",
            r"SOFTWARE\JavaSoft\Java Development Kit",
        ];

        for jdk_path in &jdk_paths {
            if let Ok(java_soft) = hklm.open_subkey(jdk_path) {
                // Get all version subkeys
                if let Ok(version_keys) = java_soft.enum_keys().collect::<Result<Vec<_>, _>>() {
                    for version_key in version_keys {
                        if let Ok(version_reg) = java_soft.open_subkey(&version_key)
                            && let Ok(java_home) = version_reg.get_value::<String, _>("JavaHome") {
                                let path = PathBuf::from(java_home);
                                if path.exists()
                                    && let Some(installation) = JavaInstallation::from_path(path) {
                                        installations.push(installation);
                                    }
                            }
                    }
                }
            }
        }

        Ok(installations)
    }

    /// Detect which Java installation is currently active
    fn detect_current_version(&self, installations: &mut [JavaInstallation]) {
        use which::which;

        // Try to find java.exe in PATH
        if let Ok(java_path) = which("java") {
            // Get the bin directory containing java.exe
            if let Some(bin_path) = java_path.parent()
                // Get the parent directory (should be JAVA_HOME)
                && let Some(java_home) = bin_path.parent() {
                    // Find matching installation
                    for installation in installations.iter_mut() {
                        if installation.java_home == java_home {
                            installation.is_default = true;
                            info!(
                                "Current active Java: {} {}",
                                installation.version, installation.vendor
                            );
                            return;
                        }
                    }
                }
        }
    }
}

/// Detect Java version from an executable
pub async fn detect_java_version(java_exe: &PathBuf) -> Result<String> {
    use tokio::process::Command;

    let output = Command::new(java_exe).args(["-version"]).output().await?;

    let stderr = String::from_utf8_lossy(&output.stderr);

    // Parse version from output (usually in stderr)
    for line in stderr.lines() {
        if line.contains("version") {
            // Extract version string
            if let Some(start) = line.find('"')
                && let Some(end) = line[start + 1..].find('"') {
                    let version = &line[start + 1..start + 1 + end];
                    // Normalize version (remove leading 1. for Java 8 and below)
                    let version = normalize_java_version(version);
                    return Ok(version);
                }
        }
    }

    Err(anyhow::anyhow!("Could not parse Java version"))
}

impl JavaInstallation {
    /// Create a new JavaInstallation from a path
    pub fn from_path(path: PathBuf) -> Option<Self> {
        // Try to detect version and vendor from the path
        let path_str = path.to_string_lossy();

        // Extract version from path (common patterns)
        let version = extract_version_from_path(&path_str)?;

        // Extract vendor from path
        let vendor = extract_vendor_from_path(&path_str);

        let java_home = path.clone();
        let bin_path = path.join("bin");

        // Check if java.exe exists
        if !bin_path.join("java.exe").exists() {
            return None;
        }

        Some(JavaInstallation {
            version,
            vendor,
            architecture: "x64".to_string(), // Default, should detect properly
            path,
            java_home,
            bin_path,
            is_default: false,
        })
    }
}

// Helper functions
fn extract_version_from_path(path: &str) -> Option<String> {
    // Common version patterns
    let patterns = [
        r"jdk-?(1\.)?(\d+)(\.\d+)*", // Handle 1.8.x format for Java 8
        r"java-?(1\.)?(\d+)(\.\d+)*",
        r"(1\.)?(\d+)(\.\d+)*", // Any numeric version
    ];

    for pattern in patterns {
        if let Ok(re) = Regex::new(pattern)
            && let Some(caps) = re.captures(path) {
                // If we have a "1." prefix (like 1.8), use the second group (8)
                // Otherwise use the major version directly
                if let Some(major) = caps.get(2) {
                    let version = major.as_str();
                    // Special case for Java 8
                    if version == "8" && path.contains("1.8") {
                        return Some("8".to_string());
                    }
                    return Some(version.to_string());
                }
            }
    }

    None
}

fn extract_vendor_from_path(path: &str) -> String {
    let path_lower = path.to_lowercase();

    if path_lower.contains("openjdk") {
        "openjdk".to_string()
    } else if path_lower.contains("semeru") {
        "semeru".to_string()
    } else if path_lower.contains("ibm") || path_lower.contains("oracle") {
        "ibm".to_string()
    } else if path_lower.contains("openj9") {
        "openj9".to_string()
    } else if path_lower.contains("temurin") {
        "temurin".to_string()
    } else if path_lower.contains("amazon") || path_lower.contains("corretto") {
        "corretto".to_string()
    } else {
        "unknown".to_string()
    }
}
