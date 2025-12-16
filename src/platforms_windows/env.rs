/// Windows-specific environment modification
use anyhow::Result;
use std::env;

/// Modify the parent process environment on Windows
/// This sets the environment variable for the current process only
pub fn modify_parent_env(key: &str, value: &str) -> Result<()> {
    // Set for current process
    unsafe {
        env::set_var(key, value);
    }

    Ok(())
}

/// Update PATH in parent process environment
pub fn update_parent_path(java_bin: &str) -> Result<()> {
    let current_path = env::var("PATH").unwrap_or_default();
    let new_path = if current_path.is_empty() {
        java_bin.to_string()
    } else {
        // Remove existing Java paths and add the new one at the beginning
        let paths: Vec<&str> = current_path.split(';').collect();
        let filtered: Vec<&str> = paths
            .into_iter()
            .filter(|p| {
                let p_lower = p.to_lowercase();
                !p_lower.contains("java") && !p_lower.contains("jdk") && !p_lower.contains("jre")
            })
            .collect();

        format!("{};{}", java_bin, filtered.join(";"))
    };

    unsafe {
        env::set_var("PATH", &new_path);
    }

    Ok(())
}

