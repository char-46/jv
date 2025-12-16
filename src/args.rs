use clap::{Parser, Subcommand};

/// Java Version Switcher - Manage multiple Java installations
#[derive(Parser)]
#[command(name = "jv")]
#[command(version = "0.1.0")]
#[command(about = "Java Version Switcher", long_about = None)]
#[command(disable_version_flag = true)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Commands>,

    /// List all available Java versions
    #[arg(short = 'l', long = "list", alias = "ls", alias = "-0")]
    pub list: bool,

    /// Show detailed information in list
    #[arg(long)]
    pub detailed: bool,

    /// Switch to the latest version matching specified version number
    #[arg(short = 'n', long = "next", value_name = "VERSION")]
    pub next_version: Option<String>,

    /// Specify JVM vendor
    #[arg(long = "vendor", value_name = "VENDOR")]
    pub vendor: Option<String>,

    /// Filter by architecture (e.g., x64, x86, aarch64, arm64, ppc64le, s390x)
    #[arg(long = "arch", value_name = "ARCH")]
    pub arch: Option<String>,

    /// Show current Java version from environment
    #[arg(short = '0', long = "current")]
    pub show_current: bool,

    /// Switch to specific Java version using compact identifier (alias for switch)
    #[arg(short = 'V', long = "switch-identifier", value_name = "IDENTIFIER")]
    pub switch_identifier: Option<String>,

    /// Switch to specific Java installation path (alias for switch -P)
    #[arg(short = 'P', long = "switch-path", value_name = "PATH")]
    pub switch_path: Option<String>,

    /// Enable verbose output
    #[arg(short = 'v', long = "verbose")]
    pub verbose: bool,
}

#[derive(Subcommand)]
pub enum Commands {
    /// List all available Java versions
    List {
        /// Show detailed information
        #[arg(long)]
        detailed: bool,
        /// Enable verbose output
        #[arg(short, long)]
        verbose: bool,
    },
    /// Switch to a specific Java version
    Switch {
        /// Java version to switch to (e.g., 17, 11.0.2, 8)
        version: String,
        /// JVM vendor (e.g., openjdk, temurin, semeru)
        #[arg(short, long)]
        vendor: Option<String>,
        /// Filter by architecture (e.g., x64, x86, aarch64, arm64, ppc64le, s390x)
        #[arg(long = "arch", value_name = "ARCH")]
        arch: Option<String>,
        /// Direct path to Java installation
        #[arg(short = 'P', long = "path", value_name = "PATH")]
        path: Option<String>,
        /// Only set environment variables, don't create symlink
        #[arg(long = "env-only")]
        env_only: bool,
        /// Set user environment variables permanently
        #[arg(short = 'g', long = "global")]
        global: bool,
    },
    /// Show current Java version from environment
    Current,
    /// Initialize configuration file
    Init,
    /// Detect Java installations
    Detect {
        /// Show detailed detection information
        #[arg(long)]
        detailed: bool,
    },
    /// Configure symlink target path
    Config {
        #[command(subcommand)]
        action: ConfigAction,
    },
}

#[derive(Subcommand)]
pub enum ConfigAction {
    /// Set configuration values
    Set {
        /// Configuration key to set (e.g., target-path, search-path)
        key: String,
        /// Value to set
        value: String,
    },
    /// Show current configuration
    Show,
    /// Get a specific configuration value
    Get {
        /// Configuration key to get
        key: String,
    },
    /// Reset configuration to defaults
    Reset,
    /// Add a search path for Java installations
    AddSearchPath {
        /// Directory path to search for Java installations
        path: String,
    },
    /// Remove a search path
    RemoveSearchPath {
        /// Directory path to remove from search paths
        path: String,
    },
}
