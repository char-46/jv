use crate::config_raw::RawJavaConfig;
use crate::core::{JavaConfig, JavaInstallation};
use crate::default_config::default_config;
use crate::path_utils::PathUtils;
use anyhow::Result;
use std::path::PathBuf;
use tokio::fs;


/// Configuration manager
pub struct ConfigManager {
    config_path: PathBuf,
    config: JavaConfig,
}

impl ConfigManager {
    /// Create a new configuration manager
    pub fn new() -> Result<Self> {
        let config_path = crate::default_config::get_config_path()?;
        let config = if config_path.exists() {
            load_config(&config_path)?
        } else {
            default_config()
        };

        Ok(ConfigManager {
            config_path,
            config,
        })
    }

    /// Load configuration from file
    pub async fn load(&mut self) -> Result<()> {
        if self.config_path.exists() {
            self.config = load_config(&self.config_path)?;
        } else {
            self.config = default_config();
            self.save().await?;
        }
        Ok(())
    }

    /// Save configuration to file
    pub async fn save(&self) -> Result<()> {
        // Ensure config directory exists
        if let Some(parent) = self.config_path.parent() {
            fs::create_dir_all(parent).await?;
        }

        // Create raw config for storage
        let raw_config = RawJavaConfig {
            target_link_path: Some(PathUtils::path_for_storage(&self.config.target_link_path)?),
            search_paths: Some(
                self.config.search_paths
                    .iter()
                    .map(|p| PathUtils::path_for_storage(p).unwrap_or_default())
                    .collect()
            ),
            current_version: self.config.current_version.clone(),
            preferred_vendors: Some(self.config.preferred_vendors.clone()),
        };

        let content = toml::to_string_pretty(&raw_config)?;
        fs::write(&self.config_path, content).await?;
        Ok(())
    }

    /// Get a reference to the configuration
    pub fn get(&self) -> &JavaConfig {
        &self.config
    }

    /// Get a mutable reference to the configuration
    pub fn get_mut(&mut self) -> &mut JavaConfig {
        &mut self.config
    }

    /// Update Java installations list
    /// Note: This method will save the configuration to disk
    pub async fn update_installations(
        &mut self,
        installations: Vec<JavaInstallation>,
    ) -> Result<()> {
        self.config.installations = installations;
        self.save().await
    }

    /// Add search path
    /// Note: This method will save the configuration to disk if the path is new
    pub async fn add_search_path(&mut self, path: PathBuf) -> Result<()> {
        let expanded_path = PathUtils::expand_path(&path)?;
        if !self.config.search_paths.contains(&expanded_path) {
            self.config.search_paths.push(expanded_path);
            self.save().await
        } else {
            Ok(())
        }
    }

    /// Remove search path
    /// Note: This method will save the configuration to disk if the path exists
    pub async fn remove_search_path(&mut self, path: PathBuf) -> Result<()> {
        let expanded_path = PathUtils::expand_path(&path)?;
        let original_len = self.config.search_paths.len();
        self.config.search_paths.retain(|p| p != &expanded_path);
        if self.config.search_paths.len() != original_len {
            self.save().await
        } else {
            Ok(())
        }
    }

    /// Set configuration value by key
    /// Note: This method will save the configuration to disk
    pub async fn set_config_value(&mut self, key: &str, value: &str) -> Result<()> {
        match key {
            "target-path" => {
                // Store the original value, but expand for internal use
                self.config.target_link_path = PathUtils::expand_path(value)?;
            }
            "current-version" => {
                self.config.current_version = Some(value.to_string());
            }
            _ => {
                // For vendor preferences
                return if key.starts_with("preferred-vendors.") {
                    // Handle vendor preference updates
                    // This is a placeholder for future implementation
                    Err(anyhow::anyhow!("Vendor preference management not yet implemented"))
                } else {
                    Err(anyhow::anyhow!("Unknown configuration key: {}", key))
                }
            }
        }
        self.save().await
    }

    /// Get configuration value by key
    pub fn get_config_value(&self, key: &str) -> Result<String> {
        match key {
            "target-path" => {
                Ok(PathUtils::path_for_display(&self.config.target_link_path)?)
            }
            "current-version" => {
                self.config.current_version
                    .clone()
                    .ok_or_else(|| anyhow::anyhow!("No current version set"))
            }
            "search-paths" => {
                Ok(self.config.search_paths
                    .iter()
                    .map(|p| PathUtils::path_for_display(p).unwrap_or_default())
                    .collect::<Vec<_>>()
                    .join(","))
            }
            _ => Err(anyhow::anyhow!("Unknown configuration key: {}", key)),
        }
    }

    /// Set the current Java version
    /// Note: This method will save the configuration to disk
    pub async fn set_current_version(&mut self, version: &str) -> Result<()> {
        self.config.current_version = Some(version.to_string());
        self.save().await
    }

    /// Reset configuration to defaults
    pub async fn reset_to_defaults(&mut self) -> Result<()> {
        self.config = default_config();
        self.save().await
    }
}

/// Load configuration from file
fn load_config(path: &PathBuf) -> Result<JavaConfig> {
    let content = std::fs::read_to_string(path)
        .map_err(|e| anyhow::anyhow!("Failed to read config file: {}", e))?;

    // First try to load as raw config (new format)
    if let Ok(raw_config) = toml::from_str::<RawJavaConfig>(&content) {
        // Convert raw config to expanded config
        let mut config = default_config();

        // Apply raw config values
        if let Some(raw_target) = raw_config.target_link_path {
            config.target_link_path = PathUtils::expand_path(&raw_target)?;
        }

        if let Some(raw_paths) = raw_config.search_paths {
            config.search_paths = raw_paths
                .into_iter()
                .map(|p| PathUtils::expand_path(&p))
                .collect::<Result<Vec<_>, _>>()?;
        }

        if let Some(version) = raw_config.current_version {
            config.current_version = Some(version);
        }

        if let Some(vendors) = raw_config.preferred_vendors {
            config.preferred_vendors = vendors;
        }

        return Ok(config);
    }

    // Fallback to old format
    let mut config: JavaConfig = toml::from_str(&content)
        .map_err(|e| anyhow::anyhow!("Failed to parse config file: {}", e))?;

    // Expand environment variables and resolve relative paths
    config.target_link_path = PathUtils::expand_path(&config.target_link_path)?;
    for i in 0..config.search_paths.len() {
        let expanded = PathUtils::expand_path(&config.search_paths[i])?;
        config.search_paths[i] = expanded;
    }

    Ok(config)
}
