use anyhow::Result;
use lazy_static::lazy_static;
use regex::Regex;
use std::path::{Path, PathBuf};

lazy_static! {
    static ref ENV_VAR_REGEX: Regex = Regex::new(r"%([^%]+)%").unwrap();
}

/// Utility functions for path handling
pub struct PathUtils;

impl PathUtils {
    /// Expand environment variables and resolve relative paths
    pub fn expand_path<P: AsRef<Path>>(path: P) -> Result<PathBuf> {
        let expanded = Self::expand_env_vars(path.as_ref())?;

        // Resolve relative paths against the current directory
        if expanded.is_relative() {
            Ok(std::env::current_dir()?.join(expanded))
        } else {
            Ok(expanded)
        }
    }

    /// Expand environment variables but keep relative paths as-is
    pub fn expand_env_vars<P: AsRef<Path>>(path: P) -> Result<PathBuf> {
        let path = path.as_ref();

        // First handle ~ expansion
        let expanded = if path.starts_with("~") {
            Self::expand_from_home_path(path)?
        } else {
            path.to_path_buf()
        };

        // Then expand environment variables
        let path_str = expanded.to_string_lossy();
        let expanded_str = Self::expand_env_string(&path_str)?;

        Ok(PathBuf::from(expanded_str))
    }

    /// Convert a path to use user home directory shortcut (~)
    pub fn convert_to_home_path<P: AsRef<Path>>(path: P) -> Result<PathBuf> {
        let path = path.as_ref();

        if let Some(home_dir) = dirs::home_dir()
            && let Ok(relative) = path.strip_prefix(&home_dir) {
                let mut home_path = PathBuf::from("~");
                home_path.extend(relative);
                return Ok(home_path);
            }

        Ok(path.to_path_buf())
    }

    /// Convert a path from home directory shortcut (~) to absolute path
    pub fn expand_from_home_path<P: AsRef<Path>>(path: P) -> Result<PathBuf> {
        let path = path.as_ref();

        if path.starts_with("~")
            && let Some(home_dir) = dirs::home_dir() {
                let relative = path.strip_prefix("~").unwrap_or(Path::new(""));
                return Ok(home_dir.join(relative));
            }

        Ok(path.to_path_buf())
    }

    /// Normalize path for display (use ~ for home directory when possible)
    pub fn normalize_path<P: AsRef<Path>>(path: P) -> Result<PathBuf> {
        Self::convert_to_home_path(Self::expand_path(path)?)
    }

    /// Get path as string for storage (preserve original format when possible)
    pub fn path_for_storage<P: AsRef<Path>>(path: P) -> Result<String> {
        let path = path.as_ref();

        // Try to convert to home path format first
        if let Ok(home_path) = Self::convert_to_home_path(path) {
            Ok(home_path.to_string_lossy().to_string())
        } else {
            // Otherwise use the expanded path
            Ok(path.to_string_lossy().to_string())
        }
    }

    /// Get path as string for display (use ~ when possible)
    pub fn path_for_display<P: AsRef<Path>>(path: P) -> Result<String> {
        Ok(Self::normalize_path(path)?.to_string_lossy().to_string())
    }

    /// Get the path to java.exe given a JAVA_HOME directory
    pub fn get_java_executable_path<P: AsRef<Path>>(java_home: P) -> PathBuf {
        java_home.as_ref().join("bin").join("java.exe")
    }

    /// Check if a path contains a valid Java installation
    pub fn is_valid_java_installation<P: AsRef<Path>>(java_home: P) -> bool {
        let java_exe = Self::get_java_executable_path(java_home);
        java_exe.exists()
    }

    // Private helper methods

    /// Expand environment variables in a string
    fn expand_env_string(path_str: &str) -> Result<String> {
        if cfg!(windows) {
            // Windows environment variables - handle both %VAR% and $VAR
            let mut result = path_str.to_string();

            // First handle %VAR% format
            for caps in ENV_VAR_REGEX.captures_iter(path_str) {
                if let Some(var_match) = caps.get(1) {
                    let var_name = var_match.as_str();
                    if let Ok(var_value) = std::env::var(var_name) {
                        result = result.replace(&format!("%{}%", var_name), &var_value);
                    }
                }
            }

            // Then handle $VAR format using shellexpand
            Ok(shellexpand::env(&result)
                .map_err(|e| anyhow::anyhow!("Failed to expand environment variables: {}", e))?
                .into_owned())
        } else {
            // Unix environment variables
            Ok(shellexpand::env(path_str)
                .map_err(|e| anyhow::anyhow!("Failed to expand environment variables: {}", e))?
                .into_owned())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::env;

    #[test]
    fn test_expand_env_vars() {
        // Set a test environment variable
        unsafe { env::set_var("TEST_VAR", "test_value"); }

        let path = PathBuf::from("$TEST_VAR/path");
        let expanded = PathUtils::expand_env_vars(&path).unwrap();
        assert_eq!(expanded, PathBuf::from("test_value/path"));

        // Clean up
        unsafe { env::remove_var("TEST_VAR"); }
    }

    #[test]
    fn test_expand_from_home_path() {
        let path = PathBuf::from("~/test");
        let expanded = PathUtils::expand_from_home_path(&path).unwrap();

        if let Some(home) = dirs::home_dir() {
            assert_eq!(expanded, home.join("test"));
        }
    }

    #[test]
    fn test_convert_to_home_path() {
        if let Some(home) = dirs::home_dir() {
            let path = home.join("test");
            let normalized = PathUtils::convert_to_home_path(&path).unwrap();
            assert_eq!(normalized, PathBuf::from("~/test"));
        }
    }
}