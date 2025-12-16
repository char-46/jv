use dirs::home_dir;
use std::env;
use std::path::{Path, PathBuf};

/// Get common Java installation paths on Windows
pub fn get_common_java_paths() -> Vec<PathBuf> {
    // Standard installation paths
    let mut paths = vec![
        PathBuf::from(r"C:\Program Files\Java"),
        PathBuf::from(r"C:\Program Files (x86)\Java"),
        PathBuf::from(r"C:\Java"),
        PathBuf::from(r"C:\jdk"),
    ];

    // Add userprofile\.jdks for IDE installations (JetBrains, VSCode, etc.)
    if let Some(user_profile) = home_dir() {
        paths.push(user_profile.join(".jdks"));
        paths.push(user_profile.join(".sdkman").join("candidates").join("java"));
        paths.push(user_profile.join("scoop").join("apps").join("java"));
        paths.push(
            user_profile
                .join("AppData")
                .join("Local")
                .join("Programs")
                .join("Eclipse"),
        );
        paths.push(
            user_profile
                .join("AppData")
                .join("Local")
                .join("Programs")
                .join("AdoptOpenJDK"),
        );
    }

    // Common development directories
    if let Some(user_profile) = home_dir() {
        paths.push(user_profile.join("Development"));
        paths.push(user_profile.join("dev"));
        paths.push(user_profile.join("tools"));
    }

    // Drive root common locations
    paths.push(PathBuf::from(r"D:\Java"));
    paths.push(PathBuf::from(r"D:\jdk"));
    paths.push(PathBuf::from(r"D:\Development\Java"));

    paths
}

/// Get paths from environment variables
pub fn get_env_java_paths() -> Vec<PathBuf> {
    let mut paths = Vec::new();

    // JAVA_HOME
    if let Ok(java_home) = env::var("JAVA_HOME") {
        paths.push(PathBuf::from(java_home));
    }

    // ProgramFiles environment variables
    if let Ok(program_files) = env::var("ProgramFiles") {
        paths.push(PathBuf::from(program_files).join("Java"));
    }

    if let Ok(program_files_x86) = env::var("ProgramFiles(x86)") {
        paths.push(PathBuf::from(program_files_x86).join("Java"));
    }

    paths
}

/// Get all parent directories from PATH environment that might contain Java
pub fn get_java_paths_from_path_env() -> Vec<PathBuf> {
    let mut paths = Vec::new();

    if let Ok(path_env) = env::var("PATH") {
        for path_entry in path_env.split(';') {
            let path = PathBuf::from(path_entry);

            // If this path contains java.exe, add its parent
            if path.join("java.exe").exists()
                && let Some(parent) = path.parent()
                && let Some(java_home) = parent.parent() {
                    paths.push(java_home.to_path_buf());
                }
        }
    }

    paths
}

/// Check if a path looks like a Java installation
pub fn looks_like_java_installation(path: &Path) -> bool {
    // Check for bin directory with java.exe
    let bin_path = path.join("bin");
    if !bin_path.exists() || !bin_path.join("java.exe").exists() {
        return false;
    }

    // Additional checks
    let has_jar = bin_path.join("jar.exe").exists();
    let has_javac = bin_path.join("javac.exe").exists();
    let has_lib = path.join("lib").exists();
    let has_conf = path.join("conf").exists() || path.join("lib").join("tools.jar").exists();

    // At least 2 of these should be true for a valid JDK
    (has_jar || has_javac) && (has_lib || has_conf)
}
