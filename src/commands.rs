use crate::args::{Cli, Commands, ConfigAction};
use crate::config_manager::ConfigManager;
use crate::core::JavaInstallation;
use crate::java_detector::JavaDetector;
use crate::path_utils::PathUtils;
use crate::version::extract_major_version_from_output;
use crate::version_manager::VersionManager;
use crate::vendors::get_vendor_display_name;
use anyhow::Result;
use std::path::PathBuf;

/// Main application handler
pub struct JvApp {
    config_manager: ConfigManager,
}

impl JvApp {
    /// Create a new application instance
    pub async fn new() -> Result<Self> {
        let mut config_manager = ConfigManager::new()?;
        config_manager.load().await?;

        Ok(Self { config_manager })
    }

    /// Handle CLI commands
    pub async fn handle_command(&mut self, cli: Cli) -> Result<()> {
        // Set up logging if verbose
        if cli.verbose {
            // Initialize env_logger with debug level for verbose output
            env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("debug"))
                .format_timestamp_secs()
                .init();
        }

        let verbose = cli.verbose;
        match cli.command {
            Some(command) => self.handle_subcommand_with_verbose(command, verbose).await,
            None => self.handle_args_with_verbose(cli, verbose).await,
        }
    }

    /// Handle subcommands
    async fn handle_subcommand_with_verbose(&mut self, command: Commands, verbose: bool) -> Result<()> {
        match command {
            Commands::List { detailed, verbose: list_verbose } => {
                self.list_versions(detailed, verbose || list_verbose).await?;
            }
            Commands::Switch { version, vendor, arch, path, env_only, global } => {
                self.switch_version(&version, vendor.as_deref(), arch.as_deref(), path.as_deref(), verbose, env_only, global).await?;
            }
            Commands::Current => {
                self.check_current_version(verbose).await?;
            }
            Commands::Init => {
                self.init_config().await?;
            }
            Commands::Detect { detailed } => {
                self.detect_java(detailed, verbose).await?;
            }
            Commands::Config { action } => {
                self.handle_config(action, verbose).await?;
            }
        }
        Ok(())
    }

    /// Handle command line arguments (not subcommands)
    async fn handle_args_with_verbose(&mut self, cli: Cli, verbose: bool) -> Result<()> {
        if cli.list || cli.show_current {
            self.list_versions(cli.detailed, verbose).await?;
        } else if let Some(identifier) = cli.switch_identifier {
            // -V flag: switch using compact identifier
            // Parse the identifier to extract version, vendor, and arch if present
            let parsed = crate::identifier::parse_identifier(&identifier);
            let version = parsed.version.unwrap_or_else(|| identifier.clone());
            let vendor = parsed.vendor;
            let arch = parsed.architecture;

            self.switch_version(&version, vendor.as_deref(), arch.as_deref(), None, verbose, false, false).await?;
        } else if let Some(path) = cli.switch_path {
            // -P flag: switch using direct path
            // Use a special marker to indicate this is a direct path switch
            self.switch_version("__direct_path__", None, None, Some(&path), verbose, false, false).await?;
        } else if let Some(version) = cli.next_version {
            self.switch_version(&version, cli.vendor.as_deref(), cli.arch.as_deref(), None, verbose, false, false).await?;
        } else {
            // Default behavior: check current Java version
            self.check_current_version(verbose).await?;
        }
        Ok(())
    }

    /// List all available Java versions
    pub async fn list_versions(&self, detailed: bool, verbose: bool) -> Result<()> {
        log::info!("Starting to list Java versions (detailed={}, verbose={})", detailed, verbose);
        let config = self.config_manager.get();
        log::debug!("Loaded configuration with {} search paths", config.search_paths.len());
        let detector = JavaDetector::new(config.search_paths.clone());
        let installations = detector.detect_all().await?;

        if installations.is_empty() {
            println!("No Java installations found.");
            println!("Try running 'jv detect' to search for Java installations.");
            return Ok(());
        }

        println!("Available Java installations:");
        println!();

        if detailed {
            for inst in installations {
                let marker = if inst.is_default { "*" } else { " " };
                println!(
                    "{} {} ({}) - {}",
                    marker, inst.version, inst.vendor, inst.architecture
                );
                println!("  JAVA_HOME: {}", inst.java_home.display());
                println!("  Path: {}", inst.path.display());
                println!();
            }
        } else {
            // Pre-calculate global column widths for consistent alignment across all versions
            let mut global_max_display_id_len = 0;
            let mut global_max_version_len = 0;
            let mut global_max_vendor_len = 0;

            // First pass: calculate global maximum widths from all installations
            for inst in &installations {
                let display_id = inst.display_id();
                let vendor_display = get_vendor_display_name(&inst.vendor).trim();

                global_max_display_id_len = global_max_display_id_len.max(display_id.len());
                global_max_version_len = global_max_version_len.max(inst.version.len());
                global_max_vendor_len = global_max_vendor_len.max(vendor_display.len());
            }

            // Ensure minimum widths
            global_max_display_id_len += 3;  // Space between ID and JDK
            global_max_version_len = global_max_version_len.max(2); // Minimum width for version numbers

            // Group by major version and sort
            let mut grouped: std::collections::BTreeMap<String, Vec<JavaInstallation>> =
                std::collections::BTreeMap::new();
            for inst in installations {
                let major = inst
                    .version
                    .split('.')
                    .next()
                    .unwrap_or(&inst.version)
                    .to_string();
                grouped
                    .entry(major)
                    .or_default()
                    .push(inst);
            }

            // Sort major versions in descending order
            let mut major_versions: Vec<_> = grouped.keys().collect();
            major_versions.sort_by(|a, b| {
                // Try to parse as numbers for numeric sorting
                match (a.parse::<u32>(), b.parse::<u32>()) {
                    (Ok(a_num), Ok(b_num)) => b_num.cmp(&a_num), // Numeric descending
                    _ => b.cmp(a), // Fallback to string comparison
                }
            });

            // Use indexed iteration to check for last element
            for (index, major) in major_versions.iter().enumerate() {
                let versions = &grouped[*major];

                // Sort versions within each group (newest first)
                let mut sorted_versions: Vec<_> = versions.iter().collect();
                sorted_versions.sort_by(|a, b| {
                    // First by version (newest first) using semantic version comparison
                    let ver_a = semver::Version::parse(&a.version).unwrap_or_else(|_| semver::Version::new(0, 0, 0));
                    let ver_b = semver::Version::parse(&b.version).unwrap_or_else(|_| semver::Version::new(0, 0, 0));
                    ver_b.cmp(&ver_a)
                        .then_with(|| {
                            // Then by preferred vendor order
                            let config = self.config_manager.get();
                            let a_pos = config.preferred_vendors.iter().position(|v| v == &a.vendor).unwrap_or(999);
                            let b_pos = config.preferred_vendors.iter().position(|v| v == &b.vendor).unwrap_or(999);
                            a_pos.cmp(&b_pos)
                        })
                });

                // Print header for major version
                println!("Java {}:", major);

                // Pre-calculate all display strings
                struct DisplayLine<'a> {
                    marker: &'a str,
                    display_id: String,
                    version: &'a str,
                    vendor_display: &'a str,
                    architecture: &'a str,
                    path: std::path::Display<'a>,
                }

                let mut display_lines: Vec<DisplayLine> = Vec::new();

                // Build display lines using global widths
                for inst in sorted_versions {
                    let marker = if inst.is_default { "*" } else { " " };
                    let display_id = inst.display_id();
                    let vendor_display = get_vendor_display_name(&inst.vendor).trim();

                    display_lines.push(DisplayLine {
                        marker,
                        display_id,
                        version: &inst.version,
                        vendor_display,
                        architecture: &inst.architecture,
                        path: inst.java_home.display(),
                    });
                }

                
                // Second pass: print aligned output using global widths
                for line in display_lines {
                    // Create vendor string with proper padding inside parentheses
                    let vendor_with_parens = format!("({})", line.vendor_display);

                    println!(
                        "    {}{:<width_id$} JDK {:>version_width$}  {:<width_vendor$} {:<width_arch$} ({})",
                        line.marker,
                        line.display_id,
                        line.version,
                        vendor_with_parens,
                        line.architecture,
                        line.path,
                        width_id = global_max_display_id_len,
                        version_width = global_max_version_len,
                        width_vendor = global_max_vendor_len + 3, // +3 for parentheses
                        width_arch = 6, // Fixed width for x64 with padding
                    );
                }

                // Add empty line between different Java versions (but not after the last one)
                if index < major_versions.len() - 1 {
                    println!();
                }
            }
        }

        Ok(())
    }

    /// Switch to a specific Java version
    #[allow(clippy::too_many_arguments)]
    pub async fn switch_version(&mut self, version: &str, vendor: Option<&str>, arch: Option<&str>, path: Option<&str>, verbose: bool, env_only: bool, global: bool) -> Result<()> {
        log::info!("Switching to Java version '{}' (vendor: {:?}, arch: {:?}, path: {:?}, env_only={}, global={})",
                   version, vendor, arch, path, env_only, global);

        let config = self.config_manager.get();
        let target: JavaInstallation;
        let mut alternatives: Vec<JavaInstallation> = Vec::new();

        // Handle direct path case (when path is provided or when using -P flag)
        if version == "__direct_path__" || path.is_some() {
            // Skip normal detection when using -P flag
            let path_str = path.ok_or_else(|| anyhow::anyhow!("Path is required when using -P flag"))?;

            if path_str.is_empty() {
                return Err(anyhow::anyhow!("Path cannot be empty"));
            }

            use std::path::Path;
            let path_buf = Path::new(path_str).to_path_buf();

            // Validate the path
            if !path_buf.exists() {
                return Err(anyhow::anyhow!("Path does not exist: {}", path_buf.display()));
            }

            // Check if path points to java.exe directly or is a JAVA_HOME
            let (java_home, java_exe) = if path_buf.file_name().map(|f| f.to_str().unwrap_or("")) == Some("java.exe") {
                // Path points directly to java.exe
                if let Some(bin_dir) = path_buf.parent() {
                    if let Some(java_home_dir) = bin_dir.parent() {
                        (java_home_dir.to_path_buf(), path_buf.clone())
                    } else {
                        return Err(anyhow::anyhow!("Invalid path structure: cannot determine JAVA_HOME from {}", path_buf.display()));
                    }
                } else {
                    return Err(anyhow::anyhow!("Invalid path: cannot determine parent directory of {}", path_buf.display()));
                }
            } else {
                // Path is assumed to be JAVA_HOME
                let java_exe_path = PathUtils::get_java_executable_path(&path_buf);
                if !java_exe_path.exists() {
                    return Err(anyhow::anyhow!("Not a valid Java installation: java.exe not found in {}", path_buf.join("bin").display()));
                }
                (path_buf.clone(), java_exe_path)
            };

            // Run java -version to validate
            use tokio::process::Command;
            let output = Command::new(&java_exe)
                .args(["-version"])
                .output()
                .await?;

            if !output.status.success() {
                return Err(anyhow::anyhow!("Failed to run java -version at {}", java_exe.display()));
            }

            // Extract version information
            let stderr = String::from_utf8_lossy(&output.stderr);
            let extracted_version = extract_major_version_from_output(&stderr);

            // Create JavaInstallation from path
            target = JavaInstallation {
                version: extracted_version.clone(),
                vendor: "custom".to_string(),
                architecture: arch.unwrap_or("unknown").to_string(),
                path: java_home.clone(),
                java_home: java_home.clone(),
                bin_path: java_home.join("bin"),
                is_default: false,
            };

            println!("Using Java installation from custom path: {}", java_home.display());
            println!("Java executable: {}", java_exe.display());
            println!("Version: {}", extracted_version);
        } else {
            // Normal detection and matching
            let detector = JavaDetector::new(config.search_paths.clone());
            let installations = detector.detect_all().await?;

            // Filter by architecture if specified
            let filtered_installations: Vec<JavaInstallation> = if let Some(arch_filter) = arch {
                installations
                    .into_iter()
                    .filter(|inst| inst.architecture.to_lowercase() == arch_filter.to_lowercase())
                    .collect()
            } else {
                installations
            };

            let version_manager = VersionManager::new(config.clone());

            // Find the best matching installation and get alternatives
            log::debug!("Searching for best match among {} installations", filtered_installations.len());
            let (best, alts) = version_manager.find_best_match_with_alternatives(&filtered_installations, version, vendor)?;
            target = best;
            alternatives = alts.clone(); // Clone to keep a copy for later use

            log::info!("Switching to installation at: {}", target.java_home.display());
            if verbose {
                log::debug!("Installation details: version={}, vendor={}, path={}",
                           target.version, target.vendor, target.java_home.display());
            }
        }

        use crate::env_manager::EnvManager;

        if global {
            // Global mode: create symlink and set user environment variables
            if !env_only && path.is_none() {  // Only create symlink if not using direct path
                let version_manager = VersionManager::new(config.clone());
                version_manager.switch_to(&target).await?;
                println!("Created symlink at: {}", config.target_link_path.display());
            }

            // Set user environment variables permanently
            EnvManager::set_java_env_global(&target.java_home, &target.version)?;
            println!("User environment variables updated for Java {} ({})", target.version, target.vendor);

            // Show PATH update instructions
            if path.is_none() {
                VersionManager::show_path_instructions(&config.target_link_path);
            }
        } else {
            // Default/Session-only mode: only set session environment variables
            // This is now the default behavior - no symlink creation needed
            EnvManager::set_java_env(&target.java_home, &target.version)?;

            if env_only {
                println!("Session environment variables set for Java {} ({})", target.version, target.vendor);
            } else {
                println!("Switched to Java {} ({})", target.version, target.vendor);
            }

            // Show alternatives if any (only when not using direct path)
            if !alternatives.is_empty() && path.is_none() {
                println!();
                println!("Also matched versions:");
                for alt in &alternatives {
                    println!(
                        "  {} - JDK {} ({}) {}",
                        alt.display_id(),
                        alt.version,
                        get_vendor_display_name(&alt.vendor),
                        alt.architecture
                    );
                }
            }

            // Detect parent shell and show only the necessary commands
            let shell_type = crate::process_detector::detect_parent_shell();
            let java_home_str = target.java_home.to_string_lossy();
            let commands = shell_type.get_commands(&java_home_str);

            if !commands.is_empty() {
                println!();
                println!("Environment variables:");
                for cmd in commands {
                    println!("{}", cmd);
                }
            }
        }

        // Update configuration
        log::debug!("Updating configuration with current version: {}", target.version);
        self.config_manager
            .set_current_version(&target.version)
            .await?;

        Ok(())
    }

  
    /// Check current Java version
    pub async fn check_current_version(&self, verbose: bool) -> Result<()> {
        use tokio::process::Command;
        use which::which;

        log::info!("Checking current Java version");
        if verbose {
            log::debug!("Searching for java.exe in PATH");
        }

        // Check if java is in PATH
        match which("java") {
            Ok(java_path) => {
                log::debug!("Found java.exe at: {}", java_path.display());
                println!("Current Java from PATH:");
                println!("  Location: {}", java_path.display());

                // Get version information
                log::debug!("Executing java -version command");
                match Command::new(&java_path).args(["-version"]).output().await {
                    Ok(output) => {
                        let stderr = String::from_utf8_lossy(&output.stderr);
                        for line in stderr.lines() {
                            if line.contains("version") {
                                println!("  {}", line.trim());
                                if verbose {
                                    log::debug!("Java version: {}", line.trim());
                                }
                                break;
                            }
                        }
                    }
                    Err(e) => {
                        log::warn!("Failed to get version information: {}", e);
                        println!("  Could not get version information");
                    }
                }
            }
            Err(e) => {
                log::warn!("Java not found in PATH: {}", e);
                println!("Java not found in PATH");
                println!();
                self.list_versions(false, verbose).await?;
            }
        }

        Ok(())
    }

    /// Initialize configuration
    async fn init_config(&mut self) -> Result<()> {
        let config_path = crate::default_config::create_initial_config().await?;
        println!("Configuration created at:");
        println!("  {}", config_path.display());
        Ok(())
    }

    /// Detect Java installations
    async fn detect_java(&self, detailed: bool, verbose: bool) -> Result<()> {
        log::info!("Starting Java detection (detailed={}, verbose={})", detailed, verbose);
        let config = self.config_manager.get();
        log::debug!("Config search paths: {:?}", config.search_paths);
        let detector = JavaDetector::new(config.search_paths.clone());
        log::debug!("Total search paths being scanned: {}", detector.search_paths.len());

        println!("Detecting Java installations...");
        let installations = detector.detect_all().await?;

        if detailed || verbose {
            println!();
            println!("Search paths:");
            for (i, path) in detector.search_paths.iter().enumerate() {
                println!("  {}. {}", i + 1, path.display());
                if verbose {
                    log::debug!("Search path {}: {}", i + 1, path.display());
                }
            }
            println!();
        }

        log::info!("Detection complete: found {} Java installations", installations.len());
        println!("Found {} Java installations:", installations.len());
        for (i, inst) in installations.iter().enumerate() {
            if verbose {
                log::debug!("Installation {}: {} {} at {}", i + 1, inst.version, inst.vendor, inst.java_home.display());
            }
            if detailed {
                println!(
                    "  {}. {} {} - {}",
                    i + 1,
                    inst.version,
                    inst.vendor,
                    inst.java_home.display()
                );
            } else {
                println!("  {}. JDK {} ({})", i + 1, inst.version, inst.vendor);
            }
        }

        Ok(())
    }

    /// Handle configuration commands
    async fn handle_config(&mut self, action: ConfigAction, verbose: bool) -> Result<()> {
        log::info!("Handling configuration command");
        match action {
            ConfigAction::Set { key, value } => {
                log::info!("Setting config: {} = {}", key, value);
                self.config_manager.set_config_value(&key, &value).await?;

                // Show the set value using normalized path for display
                let display_value = self.config_manager.get_config_value(&key)?;
                println!("Set {}: {}", key, display_value);

                if verbose {
                    log::debug!("Successfully updated configuration: {}", key);
                }
            }
            ConfigAction::Show => {
                log::debug!("Showing current configuration");
                let config = self.config_manager.get();

                use crate::path_utils::PathUtils;
                println!("Configuration:");

                // Show target symlink with normalized path
                if let Ok(normalized_path) = PathUtils::path_for_display(&config.target_link_path) {
                    println!("  target-path: {}", normalized_path);
                } else {
                    println!("  target-path: {}", config.target_link_path.display());
                }

                if let Some(version) = &config.current_version {
                    println!("  current-version: {}", version);
                    if verbose {
                        log::debug!("Current version in config: {}", version);
                    }
                }

                if !config.search_paths.is_empty() {
                    println!("  search-paths:");
                    for path in &config.search_paths {
                        if let Ok(normalized_path) = PathUtils::path_for_display(path) {
                            println!("    - {}", normalized_path);
                        } else {
                            println!("    - {}", path.display());
                        }
                        if verbose {
                            log::debug!("Search path in config: {}", path.display());
                        }
                    }
                }

                if !config.preferred_vendors.is_empty() {
                    println!("  preferred-vendors: {}", config.preferred_vendors.join(", "));
                }
            }
            ConfigAction::Get { key } => {
                log::debug!("Getting configuration value for: {}", key);
                match self.config_manager.get_config_value(&key) {
                    Ok(value) => {
                        println!("{}: {}", key, value);
                        if verbose {
                            log::debug!("Retrieved configuration value: {}", key);
                        }
                    }
                    Err(e) => {
                        println!("Error: {}", e);
                        return Err(e);
                    }
                }
            }
            ConfigAction::Reset => {
                log::info!("Resetting configuration to defaults");
                self.config_manager.reset_to_defaults().await?;
                println!("Configuration reset to defaults");

                if verbose {
                    log::debug!("Successfully reset configuration");
                }
            }
            ConfigAction::AddSearchPath { path } => {
                let path = PathBuf::from(path);
                log::info!("Adding search path: {}", path.display());

                self.config_manager.add_search_path(path.clone()).await?;

                // Show the normalized path
                if let Ok(normalized_path) = PathUtils::path_for_display(&path) {
                    println!("Added search path: {}", normalized_path);
                } else {
                    println!("Added search path: {}", path.display());
                }

                if verbose {
                    log::debug!("Successfully added search path to configuration");
                }
            }
            ConfigAction::RemoveSearchPath { path } => {
                let path = PathBuf::from(path);
                log::info!("Removing search path: {}", path.display());

                self.config_manager.remove_search_path(path.clone()).await?;

                // Show the normalized path
                if let Ok(normalized_path) = PathUtils::path_for_display(&path) {
                    println!("Removed search path: {}", normalized_path);
                } else {
                    println!("Removed search path: {}", path.display());
                }

                if verbose {
                    log::debug!("Successfully removed search path from configuration");
                }
            }
        }
        Ok(())
    }
}
