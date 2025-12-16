# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

This is a Rust project named "jv" (Java Version Switcher) - a command-line tool for managing and switching between multiple Java installations on Windows (with POSIX support for future expansion). The tool uses symbolic links to manage the active Java installation and provides automatic UAC elevation with I/O redirection.

The project uses a modern flat module structure without `mod.rs` files, following Rust 2018 edition best practices.

## Current Status

The project is fully functional on Windows with the following features implemented:
- ✅ Java detection from multiple sources (registry, IDE JDKs, custom paths)
- ✅ Symbolic link management with automatic UAC elevation
- ✅ Environment variable management (JAVA_HOME, CLASSPATH, PATH)
- ✅ Flexible configuration with environment variable expansion
- ✅ Multi-vendor support with full vendor names
- ✅ Version matching and switching
- ✅ Elevated process execution with I/O redirection

## Development Commands

### Building and Running
- `cargo build` - Build the project
- `cargo run -- [args]` - Build and run the project with arguments
- `cargo build --release` - Build optimized release version

### Testing and Quality
- `cargo test` - Run all tests
- `cargo test <test_name>` - Run a specific test
- `cargo clippy` - Run linter checks
- `cargo fmt` - Format code

### Dependencies Management
- `cargo add <crate>` - Add new dependency
- `cargo update` - Update dependencies
- `cargo check` - Quick check without building

## Usage Examples

### Basic Commands
- `jv` - Show current Java version or list available versions
- `jv -l` or `jv --list` - List all detected Java installations
- `jv -l --detailed` - Show detailed Java installation information
- `jv -n 17` - Switch to Java 17 (latest 17.x version)
- `jv -n 11 --vendor temurin` - Switch to Java 11 from Temurin vendor
- `jv switch 8 --vendor openjdk` - Alternative syntax for switching

### Configuration Commands
- `jv init` - Initialize configuration file
- `jv config show` - Show current configuration
- `jv config set target-path "~/.current-java"` - Set custom symlink target path (supports ~ and env vars)
- `jv config get target-path` - Get configuration value by key
- `jv config reset` - Reset configuration to defaults
- `jv config add-search-path C:\Custom\Java` - Add custom Java search path

### Environment Management
- `jv switch 17` - Switch to Java 17 and create symlink (requires UAC elevation)
- `jv switch 17 --env-only` - Only set environment variables without creating symlink

### Utility Commands
- `jv detect` - Detect Java installations
- `jv detect --detailed` - Show detailed detection information
- `jv current` - Show current Java version from environment

## Architecture

### Module Structure
The project uses a flat module structure without `mod.rs` files (Rust 2018 style):

- `src/main.rs` - Main entry point with CLI setup
- `src/lib.rs` - Library root that re-exports all modules
- `src/args.rs` - CLI argument definitions (supports config subcommands)
- `src/commands.rs` - Command handlers and business logic
- `src/core.rs` - Core data structures (JavaInstallation, JavaConfig, JvmVendor)
- `src/java_detector.rs` - Java installation detection (scans .jdks, registry, etc.)
- `src/symlink.rs` - Windows symbolic link/junction management with UAC handling
- `src/version_manager.rs` - Version switching logic with environment setup
- `src/config_manager.rs` - Configuration file operations with raw storage
- `src/default_config.rs` - Default configuration values (default target: ~/.current-java)
- `src/paths.rs` - Path manipulation utilities
- `src/version.rs` - Version parsing and comparison
- `src/path_utils.rs` - Path expansion and normalization utilities
- `src/env_manager.rs` - Environment variable management (JAVA_HOME, PATH, CLASSPATH)
- `src/admin_executor.rs` - UAC elevation with I/O redirection (implements elevation strategies)
- `src/console_handler.rs` - Terminal detection and intelligent prompts
- `src/platforms/` - Platform-specific code (Windows/Unix)
- `src/vendors.rs` - JVM vendor-specific implementations (placeholder)

### Key Features
1. **Java Detection** - Scans common installation paths, registry, environment variables, and IDE JDK directories
2. **Symbolic Link Management** - Creates/manages symlinks to entire Java installations (not just bin)
3. **Configuration System** - Flexible config with environment variable expansion and raw storage
4. **Multi-vendor Support** - Supports OpenJDK, Temurin, Semeru (IBM/Eclipse), Corretto, etc.
5. **Version Matching** - Supports exact version, partial version (e.g., "17"), and vendor filtering
6. **Environment Management** - Automatic JAVA_HOME, CLASSPATH, and PATH configuration
7. **Privilege Management** - Automatic UAC elevation with I/O redirection on Windows

### Configuration File
Location: `%USERPROFILE%\.config\jv\config.toml`

Default symlink target: `~/.current-java` (expanded to user home directory)

The configuration supports:
- Environment variables (`%VAR%` and `$VAR`)
- Tilde expansion for home directory (`~`)
- Relative paths
- Raw config storage for preserving original values

## Platform-specific Notes

### Windows
- Automatic UAC elevation when administrator privileges are needed
- Creates symbolic links to entire Java installations (not just bin)
- Scans Windows Registry for Java installations
- Searches IDE-installed JDKs in `%USERPROFILE%\.jdks`
- Supports both symbolic links and junctions
- I/O redirection maintains console output during elevation
- Environment variable expansion with Windows `%VAR%` and Unix `$VAR` syntax
- Elevated process execution via PowerShell with multiple fallback strategies

### POSIX (Future Support)
- Will use standard Unix symlinks
- Will check `sudo` privileges for system-wide installation
- Will search common installation directories

## Dependencies

### Core Dependencies
- `clap` - Command-line argument parsing
- `tokio` - Async runtime
- `serde/toml` - Configuration file handling
- `anyhow/thiserror` - Error handling
- `semver` - Version parsing and comparison
- `regex` - Pattern matching for version extraction

### Platform Dependencies
- `windows-rs` - Windows API access for UAC and privilege checking
- `winreg` - Windows Registry access for Java detection
- `nix` - Unix system calls (for future POSIX support)
- `dirs` - Cross-platform directory paths
- `which` - Command lookup in PATH
- `walkdir` - Directory traversal
- `shellexpand` - Environment variable expansion
- `os_pipe` - Pipe creation for I/O redirection (optional)

## Implementation Details

### UAC Elevation Strategy
The project implements a robust UAC elevation system:
1. Primary method: PowerShell with `-NoNewWindow` flag and I/O inheritance
2. Fallback 1: Batch file execution with elevation
3. Fallback 2: Manual instructions for users

The elevation is handled in `admin_executor.rs` with proper error handling and cleanup.

### Environment Variable Management
- Sets JAVA_HOME to point to the symlink (`~/.current-java`)
- Sets CLASSPATH only for Java 8 and earlier
- Provides clear instructions for PATH updates
- Version-specific environment handling

### Path Expansion
The `path_utils.rs` module handles:
- Tilde (`~`) expansion to user home directory
- Windows environment variables (`%VAR%`)
- Unix-style environment variables (`$VAR`)
- Relative path resolution

### Symbolic Link Management
- Creates symlinks to entire Java installations (not just bin)
- Supports junctions as fallback
- Automatic cleanup of existing links
- UAC elevation when needed

## Future Enhancements

1. **Permanent Environment Variable Updates**: Implement registry-based PATH updates for permanent changes
2. **POSIX Support**: Add full Unix/Linux support with sudo handling
3. **GUI Integration**: Optional GUI for elevation prompts on modern terminals
4. **Batch Operations**: Switch multiple Java versions in sequence
5. **Configuration Profiles**: Save and load different Java configurations
6. **Automatic Updates**: Check for new Java versions and offer to install

## Testing Notes

To test the UAC elevation:
- Run `cargo run -- switch <version>` without admin privileges
- Accept the UAC prompt when it appears
- Verify the symlink is created at `~/.current-java`
- Check that Java can be accessed through the symlink

To test path expansion:
- Use `jv config set target-path "~/.test-java"`
- Verify the path is expanded to the full home directory path
- Test with environment variables like `%USERPROFILE%\test-java`