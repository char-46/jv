use crate::core::{JavaConfig, JavaInstallation};
use crate::env_manager::EnvManager;
use crate::path_utils::PathUtils;
use crate::symlink::SymlinkManager;
use crate::identifier::{parse_identifier, is_compact_identifier, match_installations};
use anyhow::{Context, Result};
use log::{info, warn};

/// Java version manager
pub struct VersionManager {
    config: JavaConfig,
}

/// Filter Java installations by vendor
fn filter_by_vendor<'a>(
    installations: &'a [JavaInstallation],
    vendor: Option<&str>,
) -> Vec<&'a JavaInstallation> {
    if let Some(vendor) = vendor {
        installations
            .iter()
            .filter(|inst| inst.vendor == vendor)
            .collect()
    } else {
        installations.iter().collect()
    }
}

impl VersionManager {
    /// Create a new version manager
    pub fn new(config: JavaConfig) -> Self {
        Self { config }
    }

    /// Switch to a specific Java installation
    pub async fn switch_to(&self, installation: &JavaInstallation) -> Result<()> {
        info!(
            "Switching to Java {} ({})",
            installation.version, installation.vendor
        );
        info!("JAVA_HOME: {}", installation.java_home.display());
        info!("Target symlink: {}", self.config.target_link_path.display());

        // Create symbolic link to the entire Java installation
        SymlinkManager::create_java_symlink(&installation.java_home, &self.config.target_link_path)
            .await
            .with_context(|| {
                format!(
                    "Failed to create symlink from {} to {}",
                    installation.java_home.display(),
                    self.config.target_link_path.display()
                )
            })?;

        // Set environment variables using the symlink
        EnvManager::set_java_env_with_symlink(&self.config.target_link_path, &installation.version)
            .with_context(|| "Failed to set environment variables")?;

        info!(
            "Successfully switched to Java {} ({})",
            installation.version, installation.vendor
        );

        // Show PATH update instructions
        Self::show_path_instructions(&self.config.target_link_path);

        Ok(())
    }

    /// Show instructions for PATH update
    pub fn show_path_instructions(symlink_path: &std::path::Path) {
        let symlink_bin = symlink_path.join("bin");
        println!();
        println!("Note: To use Java from the command line, add the following to your PATH:");
        println!("  {}", symlink_bin.display());
        println!();
        println!("You can update your PATH using:");
        println!("  setx PATH \"%PATH%;{}\"", symlink_bin.display());
        println!("  (Open a new command prompt after running this command)");
    }

    /// Find the best matching Java installation
    pub fn find_best_match(
        &self,
        installations: &[JavaInstallation],
        version_pattern: &str,
        vendor: Option<&str>,
    ) -> Result<JavaInstallation> {
        // Filter by vendor if specified
        let filtered = filter_by_vendor(installations, vendor);

        if filtered.is_empty() {
            return if let Some(vendor) = vendor {
                Err(anyhow::anyhow!(
                    "No Java installations found for vendor '{}'",
                    vendor
                ))
            } else {
                Err(anyhow::anyhow!("No Java installations found"))
            }
        }

        // Try exact version match first
        let exact_matches: Vec<&JavaInstallation> = filtered
            .into_iter()
            .filter(|inst| inst.version == version_pattern)
            .collect();

        if !exact_matches.is_empty() {
            // Use preferred vendor order if multiple matches
            let best_match = exact_matches.into_iter().min_by_key(|inst| {
                // Lower index = more preferred
                self.config
                    .preferred_vendors
                    .iter()
                    .position(|v| v == &inst.vendor)
                    .unwrap_or(999)
            });

            return Ok(best_match.unwrap().clone());
        }

        // Now we need to get filtered back since we consumed it above
        let filtered = filter_by_vendor(installations, vendor);

        // Try prefix match (e.g., "17" matches "17.0.2")
        let prefix_matches: Vec<&JavaInstallation> = filtered
            .into_iter()
            .filter(|inst| {
                let version_parts: Vec<&str> = inst.version.split('.').collect();
                if let Some(first_part) = version_parts.first() {
                    *first_part == version_pattern
                } else {
                    false
                }
            })
            .collect();

        if !prefix_matches.is_empty() {
            // Get the latest version among matches
            let best_match = prefix_matches.into_iter().max_by(|a, b| {
                let ver_a = semver::Version::parse(&a.version)
                    .unwrap_or_else(|_| semver::Version::new(0, 0, 0));
                let ver_b = semver::Version::parse(&b.version)
                    .unwrap_or_else(|_| semver::Version::new(0, 0, 0));
                ver_a.cmp(&ver_b)
            });

            return Ok(best_match.unwrap().clone());
        }

        Err(anyhow::anyhow!(
            "Could not find Java installation matching version '{}'{}",
            version_pattern,
            vendor
                .map(|v| format!(" for vendor '{}'", v))
                .unwrap_or_default()
        ))
    }

    /// Find all matching Java installations
    pub fn find_all_matches<'a>(
        &self,
        installations: &'a [JavaInstallation],
        version_pattern: &str,
        vendor: Option<&str>,
    ) -> Vec<&'a JavaInstallation> {
        installations
            .iter()
            .filter(|inst| {
                // Filter by vendor if specified
                if let Some(vendor) = vendor
                    && inst.vendor != vendor {
                    return false;
                }

                // Check version match
                if inst.version == version_pattern {
                    return true;
                }

                // Check prefix match (e.g., "17" matches "17.0.2")
                let version_parts: Vec<&str> = inst.version.split('.').collect();
                if let Some(first_part) = version_parts.first()
                    && *first_part == version_pattern {
                    return true;
                }

                false
            })
            .collect()
    }

    /// Parse and match using compact identifier format
    pub fn parse_and_match<'a>(&self, installations: &'a [JavaInstallation], identifier: &str) -> Result<Vec<&'a JavaInstallation>> {
        if !is_compact_identifier(identifier) {
            return Err(anyhow::anyhow!("Not a compact identifier: {}", identifier));
        }

        let parsed = parse_identifier(identifier);
        let matches = match_installations(installations, &parsed);

        if matches.is_empty() {
            return Err(anyhow::anyhow!("No matches found for identifier: {}", identifier));
        }

        Ok(matches)
    }

    /// Enhanced find_best_match that returns alternatives
    pub fn find_best_match_with_alternatives(
        &self,
        installations: &[JavaInstallation],
        version_pattern: &str,
        vendor: Option<&str>,
    ) -> Result<(JavaInstallation, Vec<JavaInstallation>)> {
        // Check if it's a compact identifier
        if is_compact_identifier(version_pattern) {
            let matches = self.parse_and_match(installations, version_pattern)?;
            let best = matches[0].clone();
            let alternatives: Vec<JavaInstallation> = matches.iter()
                .skip(1)
                .map(|&inst| inst.clone())
                .collect();
            return Ok((best, alternatives));
        }

        // Normal matching logic
        let all_matches = self.find_all_matches(installations, version_pattern, vendor);

        if all_matches.is_empty() {
            return Err(anyhow::anyhow!(
                "Could not find Java installation matching version '{}'{}",
                version_pattern,
                vendor
                    .map(|v| format!(" for vendor '{}'", v))
                    .unwrap_or_default()
            ));
        }

        // Sort matches by preference
        let mut sorted_matches: Vec<_> = all_matches.into_iter().collect();
        sorted_matches.sort_by(|a, b| {
            // First by version (newest first)
            let ver_a = semver::Version::parse(&a.version)
                .unwrap_or_else(|_| semver::Version::new(0, 0, 0));
            let ver_b = semver::Version::parse(&b.version)
                .unwrap_or_else(|_| semver::Version::new(0, 0, 0));
            ver_b.cmp(&ver_a)
                .then_with(|| {
                    // Then by preferred vendor order
                    let a_pos = self.config
                        .preferred_vendors
                        .iter()
                        .position(|v| v == &a.vendor)
                        .unwrap_or(999);
                    let b_pos = self.config
                        .preferred_vendors
                        .iter()
                        .position(|v| v == &b.vendor)
                        .unwrap_or(999);
                    a_pos.cmp(&b_pos)
                })
        });

        let best = sorted_matches[0].clone();
        let alternatives: Vec<JavaInstallation> = sorted_matches.iter()
            .skip(1)
            .map(|&inst| inst.clone())
            .collect();

        Ok((best, alternatives))
    }

    /// Get currently active Java installation
    pub fn get_current_installation<'a>(
        &self,
        installations: &'a [JavaInstallation],
    ) -> Option<&'a JavaInstallation> {
        installations.iter().find(|inst| inst.is_default)
    }

    /// Validate that a symbolic link exists and points to a valid Java installation
    pub async fn validate_symlink(&self) -> Result<()> {
        if !self.config.target_link_path.exists() {
            return Err(anyhow::anyhow!(
                "Symlink target does not exist: {}",
                self.config.target_link_path.display()
            ));
        }

        // Check if it's a symlink
        if !SymlinkManager::is_symlink(&self.config.target_link_path).await {
            warn!(
                "Target path exists but is not a symlink: {}",
                self.config.target_link_path.display()
            );
            return Err(anyhow::anyhow!(
                "Target path exists but is not a symbolic link"
            ));
        }

        // Check if java.exe exists in the linked bin directory
        let java_exe = PathUtils::get_java_executable_path(&self.config.target_link_path);
        if !java_exe.exists() {
            return Err(anyhow::anyhow!(
                "java.exe not found in symlink target/bin directory"
            ));
        }

        info!("Symlink validation successful");
        Ok(())
    }

    /// Remove the Java symlink
    pub async fn remove_symlink(&self) -> Result<()> {
        SymlinkManager::remove_symlink(&self.config.target_link_path).await
    }
}
