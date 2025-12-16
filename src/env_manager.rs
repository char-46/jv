use anyhow::Result;
use crate::env::{get_env_var, has_env_var, remove_env_var, set_env_var, filter_java_paths, update_path_with_java};
use log::{debug, info, warn};
use std::path::Path;

#[cfg(windows)]
use std::process::Command;

// Import platform-specific environment functions
#[cfg(windows)]
use crate::platforms_windows::env::{modify_parent_env, update_parent_path};

#[cfg(not(windows))]
use crate::platforms_unix::{modify_parent_env, update_parent_path};

/// Environment variable manager for Java
pub struct EnvManager;

impl EnvManager {
    /// Set Java-related environment variables
    pub fn set_java_env(java_home: &Path, version: &str) -> Result<()> {
        Self::set_java_home(java_home)?;
        Self::set_classpath(version)?;
        Self::update_path(java_home)?;


        Ok(())
    }

    /// Unset Java-related environment variables
    pub fn unset_java_env() -> Result<()> {
        // Store current values for debugging
        let java_home = get_env_var("JAVA_HOME", "");
        let classpath = get_env_var("CLASSPATH", "");

        // Remove JAVA_HOME
        remove_env_var("JAVA_HOME");
        if !java_home.is_empty() {
            info!("Unset JAVA_HOME (was: {})", java_home);
        }

        // Remove CLASSPATH
        remove_env_var("CLASSPATH");
        if !classpath.is_empty() {
            info!("Unset CLASSPATH (was: {})", classpath);
        }

        // Clean Java from PATH
        Self::clean_java_from_path()?;

        Ok(())
    }

    /// Set Java environment using symlink path
    pub fn set_java_env_with_symlink(symlink_path: &Path, version: &str) -> Result<()> {
        Self::set_java_env(symlink_path, version)?;
        Self::set_classpath(version)?;
        Self::update_path(symlink_path)
    }

    /// Check if environment variables are properly set
    pub fn check_env() -> Result<()> {
        let java_home = get_env_var("JAVA_HOME", "");
        if !java_home.is_empty() {
            info!("Current JAVA_HOME: {}", java_home);

            // Check if java.exe exists in JAVA_HOME/bin
            let java_exe = Path::new(&java_home).join("bin").join("java.exe");
            if java_exe.exists() {
                info!("java.exe found at: {}", java_exe.display());
            } else {
                warn!("java.exe not found at: {}", java_exe.display());
            }
        } else {
            info!("JAVA_HOME is not set");
        }

        let classpath = get_env_var("CLASSPATH", "");
        if !classpath.is_empty() {
            info!("Current CLASSPATH: {}", classpath);
        } else {
            info!("CLASSPATH is not set");
        }

        Ok(())
    }

    /// Set Java-related environment variables permanently for the user
    pub fn set_java_env_global(java_home: &Path, version: &str) -> Result<()> {
        let java_home_str = java_home.to_string_lossy().to_string();

        // Set JAVA_HOME for current process
        set_env_var("JAVA_HOME", &java_home_str);
        info!("Set JAVA_HOME={}", java_home_str);

        // Set JAVA_HOME permanently using setx
        #[cfg(windows)]
        {
            let output = Command::new("setx")
                .args(["JAVA_HOME", &java_home_str])
                .output()
                .map_err(|e| anyhow::anyhow!("Failed to set JAVA_HOME permanently: {}", e))?;

            if output.status.success() {
                info!("JAVA_HOME set permanently in user environment");
            } else {
                warn!("Failed to set JAVA_HOME permanently: {}",
                    String::from_utf8_lossy(&output.stderr));
            }
        }

        // Also modify parent process environment
        modify_parent_env("JAVA_HOME", &java_home_str)?;

        // Handle CLASSPATH
        Self::set_classpath(version)?;

        Ok(())
    }

    // Private helper methods

    /// Set JAVA_HOME environment variable
    fn set_java_home(java_home: &Path) -> Result<()> {
        let java_home_str = java_home.to_string_lossy();

        // Set for current process
        set_env_var("JAVA_HOME", java_home_str.as_ref());
        info!("Set JAVA_HOME={}", java_home_str);

        // Also modify parent process environment
        modify_parent_env("JAVA_HOME", java_home_str.as_ref())?;

        Ok(())
    }

    /// Set CLASSPATH based on Java version
    fn set_classpath(version: &str) -> Result<()> {
        let major_version: u32 = version.parse().unwrap_or(8);

        if major_version <= 8 {
            if !has_env_var("CLASSPATH") {
                // Set default CLASSPATH for older Java versions
                const CLASSPATH: &str = ".;."; // Current directory
                set_env_var("CLASSPATH", CLASSPATH);
                info!("Set CLASSPATH={}", CLASSPATH);
            } else {
                debug!("CLASSPATH already set, keeping existing value");
            }
        } else {
            // For Java 9+, if CLASSPATH is set to default values, clear it
            let classpath = get_env_var("CLASSPATH", "");
            if !classpath.is_empty() {
                if classpath == ".;." || classpath == "." || classpath.is_empty() {
                    remove_env_var("CLASSPATH");
                    info!("Cleared CLASSPATH for Java {}", version);
                } else {
                    debug!("Keeping custom CLASSPATH for Java {}", version);
                }
            }
        }
        Ok(())
    }

    /// Update PATH to include Java bin directory
    fn update_path(java_home: &Path) -> Result<()> {
        let bin_path = java_home.join("bin");
        let bin_path_str = bin_path.to_string_lossy();

        // Update parent process PATH
        update_parent_path(bin_path_str.as_ref())?;

        // Also update current process PATH
        let separator = if cfg!(windows) { ';' } else { ':' };
        let new_path = update_path_with_java(bin_path_str.as_ref(), separator);
        set_env_var("PATH", &new_path);
        info!("Updated PATH to include: {}", bin_path_str);

        Ok(())
    }

    /// Clean Java directories from PATH
    fn clean_java_from_path() -> Result<()> {
        let current_path = get_env_var("PATH", "");
        if !current_path.is_empty() {
            let path_entries: Vec<&str> = current_path.split(';').collect();
            let original_len = path_entries.len();
            let filtered_paths = filter_java_paths(path_entries);

            if filtered_paths.len() != original_len {
                let new_path = filtered_paths.join(";");
                set_env_var("PATH", &new_path);
                info!("Removed Java directories from PATH");
            }
        }
        Ok(())
    }
}