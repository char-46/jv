# JV - Java Version Switcher

A command-line tool for managing and switching between multiple Java installations on Windows (with POSIX support planned for future expansion).

---

[English](#readme) | [中文](README.cn.md)

---

## Feature Status

### ✅ Implemented Features (Windows - Complete)

- 🔍 **Automatic Java Detection** - Scans common installation paths, registry, environment variables, and IDE JDK directories
- 🔗 **Symbolic Link Management** - Creates/manages symlinks to entire Java installations (not just bin directory)
- ⚙️ **Configuration Management** - Flexible config with environment variable expansion and relative paths
- 🏭 **Multi-vendor Support** - Supports OpenJDK, Temurin, Semeru (IBM/Eclipse), Corretto, and more
- 🎯 **Smart Version Matching** - Supports exact versions, partial versions (e.g., "17"), and vendor filtering
- 💻 **Windows Focused** - Automatic UAC elevation with I/O redirection
- 🌍 **Environment Management** - Automatic JAVA_HOME and PATH configuration
- 🔄 **Session & Global Modes** - Session-only environment changes or permanent user environment variables
- 📦 **Compact Identifiers** - Quick switching with `-V:temurin-17-x64` syntax
- 🛠️ **Direct Path Support** - Switch to any Java installation using `-P:path/to/jdk`

### ⚠️ Partially Implemented Features

- 🐧 **POSIX Support** - Module structure exists but needs full implementation for Linux/macOS
- 🏭 **Vendor-Specific Logic** - Basic vendor support exists but lacks advanced vendor-specific features
- 📋 **Advanced Configuration** - Configuration profiles and batch operations are not yet implemented

### ❌ Unimplemented Features

- 🖥️ **GUI Integration** - No graphical user interface or modern terminal integration
- 🔄 **Batch Operations** - Cannot switch multiple Java versions in sequence
- 🔍 **Auto-Update Checking** - No automatic detection of new Java versions
- 💾 **Configuration Profiles** - No support for saving/loading different Java configurations
- ⚡ **Performance Optimization** - No caching or parallel scanning for faster detection
- 🧪 **Comprehensive Testing** - Limited test coverage, need more integration and end-to-end tests
- 📊 **Registry PATH Updates** - Permanent system-wide PATH updates require manual steps

## Potential Extension Directions

### 🚀 Platform Extensions
- **Cross-platform GUI** - Electron/Tauri desktop application for better UX
- **IDE Plugins** - IntelliJ IDEA, VS Code, Eclipse extensions for integrated Java management
- **Container Support** - Docker integration for containerized Java environments

### 🏢 Enterprise Features
- **Team Profiles** - Shared Java configurations for development teams
- **Centralized Configuration** - Company-wide Java version policies
- **CI/CD Integration** - Jenkins, GitHub Actions, GitLab CI support
- **Analytics Dashboard** - Usage statistics and version preference analytics

### 🔧 Developer Tools
- **Package Manager Integration** - Maven, Gradle, SBT automatic version management
- **Version Pinning** - Project-level Java version requirements enforcement
- **Cloud Java Services** - AWS SDK, Azure, GCP Java runtime management
- **API Server** - REST API for remote Java version management

### 📈 Advanced Features
- **Automatic Environment Detection** - Detect and configure for different shells automatically
- **Java SDK Management** - Separate management for JDKs vs JREs
- **Security Scanning** - Check for known vulnerabilities in Java installations
- **Backup & Restore** - Save and restore complete Java environment configurations

## Installation

### Building from Source

```bash
# Clone the repository
git clone https://github.com/yourusername/jv.git
cd jv

# Build the project
cargo build --release

# Add the executable to your PATH
cp target/release/jv.exe /usr/local/bin/  # Linux/Mac
# Or add D:\proj\jv\target\release\jv.exe to Windows PATH
```

## Usage

### Basic Commands

```bash
# Show current Java version or list available versions
jv

# List all detected Java installations
jv -l
# or
jv --list

# Show detailed Java installation information
jv -l --detailed

# Switch to Java 17 (latest 17.x version) - session only
jv -n 17
# or
jv switch 17

# Switch to specific vendor's Java 11 - session only
jv -n 11 --vendor temurin
# or
jv switch 11 --vendor temurin

# Switch and update only environment variables (same as default behavior)
jv switch 17 --env-only

# Switch and create symlink with persistent user environment variables
jv switch 17 -g
# or
jv switch 17 --global

# Check current Java version from environment
jv
# or
jv current
```

### Configuration Commands

```bash
# Initialize configuration file
jv init

# Show current configuration
jv config show

# Set custom symlink target path (supports ~ and environment variables)
jv config set target-path "~/.current-java"

# Set configuration using key-value pairs
jv config set target-path "%USERPROFILE%\java"
jv config get target-path

# Add custom Java search path
jv config add-search-path "C:\Custom\Java"

# Reset configuration to defaults
jv config reset
```

### Utility Commands

```bash
# Detect Java installations (with detailed output)
jv detect --detailed

# Show help information
jv --help

# Show version information
jv --version
```

## Configuration

Configuration file location: `%USERPROFILE%\.config\jv\config.toml`

Default symlink target: `~/.current-java` (expanded to user home directory)

Example configuration:

```toml
# Raw configuration with environment variables and relative paths
target_link_path = "~\\.current-java"
search_paths = [
    "C:\\Java",
    "D:\\Java",
    "%USERPROFILE%\\.jdks"
]
current_version = "17"
preferred_vendors = ["openjdk", "temurin", "semeru", "corretto"]
```

### Path Configuration

- Supports `~` for home directory expansion
- Supports Windows environment variables (`%VAR%`)
- Supports Unix-style environment variables (`$VAR`)
- Accepts relative paths (resolved from config directory)

### Environment Variables

The tool automatically sets:
- `JAVA_HOME` - Points to the symlink (`~/.current-java`)
- `CLASSPATH` - Only for Java 8 and earlier (cleared for Java 9+)
- `PATH` - Provides instructions to add `~/.current-java/bin` to PATH

## Architecture

### Project Structure

The project uses a flat module structure without `mod.rs` files (Rust 2018 style):

```
src/
├── main.rs              # Main entry point with CLI setup
├── lib.rs               # Library root that re-exports all modules
├── args.rs              # CLI argument definitions
├── commands.rs          # Command handlers and business logic
├── core.rs              # Core data structures (JavaInstallation, JavaConfig, JvmVendor)
├── java_detector.rs     # Java installation detection (scans .jdks, registry, etc.)
├── symlink.rs           # Windows symbolic link/junction management with UAC handling
├── version_manager.rs   # Version switching logic with environment setup
├── config_manager.rs    # Configuration file operations with raw storage
├── default_config.rs    # Default configuration values
├── paths.rs             # Path manipulation utilities
├── version.rs           # Version parsing and comparison
├── path_utils.rs        # Path expansion and normalization utilities
├── env_manager.rs       # Environment variable management (JAVA_HOME, PATH, etc.)
├── admin_executor.rs    # UAC elevation with I/O redirection
├── console_handler.rs   # Terminal detection and intelligent prompts
├── platforms/           # Platform-specific code (Windows/Unix)
└── vendors.rs           # JVM vendor-specific implementations (placeholder)
```

### Key Features

1. **Java Detection** - Scans common installation paths, registry, environment variables, and IDE JDK directories
2. **Flexible Switching Modes**:
   - **Session Mode** (default): Only sets environment variables for current terminal
   - **Global Mode** (`-g`): Creates symlink and sets permanent user environment variables
3. **Configuration System** - Flexible config with environment variable expansion, relative paths, and raw storage
4. **Multi-vendor Support** - Supports OpenJDK, Temurin, Semeru (IBM/Eclipse), Corretto, etc.
5. **Version Matching** - Supports exact versions, partial versions (e.g., "17"), and vendor filtering
6. **Environment Management** - Smart JAVA_HOME and CLASSPATH configuration based on Java version
7. **Privilege Management** - Automatic UAC elevation only when creating symlinks on Windows

## Platform-specific Notes

### Windows

- **Session Mode** (default): Fast switching without administrator privileges
- **Global Mode** (`-g`): Creates symbolic links and updates user environment variables
- Automatic UAC elevation only when creating symlinks
- Uses `setx` command for permanent environment variable storage
- Scans Windows Registry for Java installations
- Searches IDE-installed JDKs in `%USERPROFILE%\.jdks`
- Supports both symbolic links and junctions
- I/O redirection maintains console output during elevation
- Environment variable expansion with Windows `%VAR%` and Unix `$VAR` syntax

### POSIX (Future Support)

- Will use standard Unix symlinks
- Will check `sudo` privileges for system-wide installation
- Will search common installation directories

## Development

### Building and Running

```bash
# Build the project
cargo build

# Run the project
cargo run -- [args]

# Build release version
cargo build --release

# Run tests
cargo test

# Lint checks
cargo clippy

# Format code
cargo fmt
```

### Dependencies Management

```bash
# Add new dependency
cargo add <crate>

# Update dependencies
cargo update

# Quick check without building
cargo check
```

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

## Examples

### Detecting and Switching Java Versions

```bash
# List all detected Java installations with vendor information
jv --list

# Example output:
# Java 8:
#     JDK 8        (Eclipse Semeru (IBM))
#     Command: jv switch 8 --vendor semeru
#
# Java 25:
#     JDK 25       (Eclipse Temurin     )
#     Command: jv switch 25 --vendor temurin
#
# Java 21:
# *   JDK 21       (Eclipse Temurin     )
#     Command: jv switch 21 --vendor temurin
#
# Java 17:
#     JDK 17       (Eclipse Temurin     )
#     Command: jv switch 17 --vendor temurin

# Switch to Java 17 (automatic UAC elevation if needed)
jv switch 17

# Example output:
# Requesting administrator privileges...
# Switched to Java 17 (temurin)
# JAVA_HOME: C:\Users\haosi\.jdks\temurin-17.0.17
#
# Note: To use Java from the command line, add the following to your PATH:
#   C:\Users\haosi\.current-java\bin
#
# You can update your PATH using:
#   setx PATH "%PATH%;C:\Users\haosi\.current-java\bin"
#   (Open a new command prompt after running this command)
```

### Configuring Custom Paths

```bash
# Add custom Java installation directory
jv config add-search-path "D:\Development\JDKs"

# Set custom symlink path with environment variable expansion
jv config set target-path "%USERPROFILE%\my-java"

# Use ~ for home directory
jv config set target-path "~/.current-java"
```

## Troubleshooting

### Permission Errors

The tool automatically requests UAC elevation when needed. If you encounter permission errors:

1. Ensure you're running on Windows with administrator privileges
2. Check if symbolic links are enabled on your system:
   ```cmd
   fsutil behavior query SymlinkEvaluation
   ```
3. If needed, enable symbolic links as administrator:
   ```cmd
   fsutil behavior set SymlinkEvaluation L2L:1 R2R:1 L2R:1 R2L:1
   ```

### Java Installations Not Found

If `jv detect` doesn't find your Java installations:

1. Ensure Java is properly installed
2. Check `.jdks` directory scanning (IntelliJ IDEA JDKs)
3. Try adding a custom search path:
   ```bash
   jv config add-search-path "YourJavaInstallationPath"
   ```
4. Verify Windows Registry entries for Java installation

### Broken Symlinks

If the symbolic link is corrupted:

```bash
# Check current symlink status
jv current

# The symlink is located at ~/.current-java (or your configured target)
# Verify with:
ls -la ~/.current-java

# Switch to the desired version again
jv switch <version-number>
```

### Environment Variables Not Working

After switching Java versions, if Java is not recognized in the command line:

1. The tool sets environment variables for the current process only
2. To make changes permanent, update your system PATH:
   ```cmd
   setx PATH "%PATH%;C:\Users\YourUser\.current-java\bin"
   ```
3. Open a new command prompt after running the setx command
4. Verify with: `java -version`

## Contributing

Issues and Pull Requests are welcome!

### Development Workflow

1. Fork the project
2. Create a feature branch (`git checkout -b feature/amazing-feature`)
3. Commit your changes (`git commit -m 'Add some amazing feature'`)
4. Push to the branch (`git push origin feature/amazing-feature`)
5. Open a Pull Request

### Code Style

This project uses `rustfmt` for code formatting and `clippy` for code checking:

```bash
cargo fmt
cargo clippy -- -D warnings
```

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

---

[English](#readme) | [中文](README.cn.md)

## Acknowledgments

- [Rust](https://www.rust-lang.org/) - Systems programming language
- [clap](https://github.com/clap-rs/clap) - Command-line argument parsing
- [tokio](https://tokio.rs/) - Async runtime
- All contributors and users who support this project!

---

## Contribution Statement

The majority of this project's code was generated by an AI assistant [Claude](https://claude.ai). Humans are responsible for requirement definition, code review, and functional testing.

The AI generated includes but is not limited to:
- Complete project architecture and module design
- All Rust code implementations
- Automated tests and documentation writing
- Project configuration and dependency management

This AI-assisted development approach demonstrates the potential of artificial intelligence in software development, capable of quickly transforming concepts into executable, high-quality code.