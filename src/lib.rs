// Re-export modules directly without using mod.rs
pub mod args;
pub mod admin_executor;
pub mod commands;
pub mod config_manager;
pub mod config_raw;
pub mod console_handler;
pub mod core;
pub mod default_config;
pub mod env;
pub mod env_manager;
pub mod error;
pub mod identifier;
pub mod java_detector;
pub mod path_utils;
pub mod paths;
pub mod platforms_unix;
pub mod platforms_windows;
pub mod platforms_windows_privilege;
pub mod platforms_windows_env;
pub mod process_detector;
pub mod symlink;
pub mod vendors;
pub mod version;
pub mod version_manager;

// Re-export main types and functions for convenience
pub use args::*;
pub use commands::*;
pub use core::*;
pub use default_config::*;
pub use paths::*;
pub use symlink::*;

pub use config_manager::ConfigManager;
// Core types that are commonly used
pub use java_detector::JavaDetector;
pub use symlink::SymlinkManager;
pub use version_manager::VersionManager;

// Core data structures
pub use java_detector::detect_java_version;
pub use paths::{get_common_java_paths, get_env_java_paths, get_java_paths_from_path_env};
pub use version::{compare_versions, get_major_version, is_newer, parse_java_version};
