use crate::core::{JavaConfig, JvmVendor};
use anyhow::Result;
use std::path::PathBuf;

/// Get default configuration
pub fn default_config() -> JavaConfig {
    // Get home directory for default target path
    let home_dir = dirs::home_dir().unwrap_or_else(|| PathBuf::from("."));
    let default_target = home_dir.join(".current-java");

    JavaConfig {
        installations: Vec::new(),
        target_link_path: default_target,
        current_version: None,
        search_paths: vec![PathBuf::from(r"C:\Java"), PathBuf::from(r"D:\Java")],
        preferred_vendors: vec![
            "openjdk".to_string(),
            "temurin".to_string(),
            "semeru".to_string(),
            "corretto".to_string(),
        ],
    }
}

/// Get default JVM vendor configurations
pub fn default_vendors() -> Vec<JvmVendor> {
    vec![
        JvmVendor {
            name: "openjdk".to_string(),
            display_name: "OpenJDK".to_string(),
            search_patterns: vec![
                "jdk-*".to_string(),
                "java-*".to_string(),
                "openjdk-*".to_string(),
            ],
            registry_keys: vec![r"SOFTWARE\JavaSoft\JDK".to_string()],
        },
        JvmVendor {
            name: "temurin".to_string(),
            display_name: "Eclipse Temurin".to_string(),
            search_patterns: vec!["temurin-*".to_string(), "jdk-temurin-*".to_string()],
            registry_keys: vec![r"SOFTWARE\JavaSoft\JDK".to_string()],
        },
        JvmVendor {
            name: "semeru".to_string(),
            display_name: "Eclipse Semeru".to_string(),
            search_patterns: vec!["semeru-*".to_string(), "ibm-semeru-*".to_string()],
            registry_keys: vec![r"SOFTWARE\IBM\Java2 Development Kit".to_string()],
        },
        JvmVendor {
            name: "openj9".to_string(),
            display_name: "OpenJ9".to_string(),
            search_patterns: vec!["openj9-*".to_string(), "adoptopenj9-*".to_string()],
            registry_keys: vec![],
        },
        JvmVendor {
            name: "corretto".to_string(),
            display_name: "Amazon Corretto".to_string(),
            search_patterns: vec!["amazon-corretto-*".to_string(), "corretto-*".to_string()],
            registry_keys: vec![],
        },
        JvmVendor {
            name: "ibm".to_string(),
            display_name: "IBM JDK".to_string(),
            search_patterns: vec!["ibm-java-*".to_string(), "websphere-*".to_string()],
            registry_keys: vec![r"SOFTWARE\IBM\Java Development Kit".to_string()],
        },
        JvmVendor {
            name: "oracle".to_string(),
            display_name: "Oracle JDK".to_string(),
            search_patterns: vec!["oracle-java-*".to_string(), "jdk-*".to_string()],
            registry_keys: vec![r"SOFTWARE\JavaSoft\Java Development Kit".to_string()],
        },
    ]
}

/// Create initial configuration file
pub async fn create_initial_config() -> Result<PathBuf> {
    let config_path = get_config_path()?;

    // Ensure directory exists
    if let Some(parent) = config_path.parent() {
        tokio::fs::create_dir_all(parent)
            .await
            .map_err(|e| anyhow::anyhow!("Failed to create config directory: {}", e))?;
    }

    // Write default config
    let config = default_config();
    let content = toml::to_string_pretty(&config)
        .map_err(|e| anyhow::anyhow!("Failed to serialize config: {}", e))?;
    tokio::fs::write(&config_path, content)
        .await
        .map_err(|e| anyhow::anyhow!("Failed to write config file: {}", e))?;

    Ok(config_path)
}

/// Get the full path to the configuration file
pub fn get_config_path() -> Result<PathBuf> {
    let config_dir =
        dirs::config_dir().ok_or_else(|| anyhow::anyhow!("Could not find config directory"))?;

    Ok(config_dir.join("jv").join("config.toml"))
}
