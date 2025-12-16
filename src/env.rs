// Common environment variable utilities

use std::env;

/// Get environment variable with default value
pub fn get_env_var(key: &str, default: &str) -> String {
    env::var(key).unwrap_or_else(|_| default.to_string())
}

/// Check if environment variable exists
pub fn has_env_var(key: &str) -> bool {
    env::var(key).is_ok()
}

/// Set environment variable safely
pub fn set_env_var(key: &str, value: &str) {
    unsafe {
        env::set_var(key, value);
    }
}

/// Get or set environment variable with a function for the default value
pub fn get_or_set_env_var<F>(key: &str, default_fn: F) -> String
where
    F: FnOnce() -> String
{
    match env::var(key) {
        Ok(value) => value,
        Err(_) => {
            let value = default_fn();
            set_env_var(key, &value);
            value
        }
    }
}

/// Remove environment variable if it exists
pub fn remove_env_var(key: &str) {
    unsafe {
        env::remove_var(key);
    }
}

/// Update PATH by prepending a new path
pub fn prepend_to_path(new_path: &str) -> String {
    let current_path = env::var("PATH").unwrap_or_default();
    if current_path.is_empty() {
        new_path.to_string()
    } else {
        format!("{};{}", new_path, current_path)
    }
}

/// Check if a path is Java-related
fn is_java_path(path: &str) -> bool {
    let path_lower = path.to_lowercase();
    path_lower.contains("java") || path_lower.contains("jdk") || path_lower.contains("jre")
}

/// Filter out Java-related paths from a list of paths
pub fn filter_java_paths(paths: Vec<&str>) -> Vec<String> {
    paths
        .into_iter()
        .filter(|p| !is_java_path(p))
        .map(|p| p.to_string())
        .collect()
}

/// Update PATH by removing Java-related paths and prepending new Java path
pub fn update_java_path(java_bin: &str) -> String {
    update_path_with_java(java_bin, ';')
}

/// Update PATH with a new Java bin directory and separator
pub fn update_path_with_java(java_bin: &str, separator: char) -> String {
    let current_path = env::var("PATH").unwrap_or_default();
    if current_path.is_empty() {
        return java_bin.to_string();
    }

    let path_entries: Vec<&str> = current_path.split(separator).collect();
    let filtered_paths = filter_java_paths(path_entries);

    format!("{}{}{}", java_bin, separator, filtered_paths.join(&separator.to_string()))
}