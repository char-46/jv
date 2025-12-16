/// Windows-specific environment modification
use crate::env::{set_env_var, update_java_path};
use anyhow::Result;
use std::env;
use std::fs;
use std::path::PathBuf;

/// Modify the parent process environment on Windows
/// This generates a batch file that the user can source to update their session
pub fn modify_parent_env(key: &str, value: &str) -> Result<()> {
    // Set for current process
    set_env_var(key, value);

    // Generate batch file for environment update
    let batch_file = generate_env_batch_file(key, value, None)?;

    println!();
    println!("To apply environment variables to your current session, run:");
    println!("  {}", batch_file.display());
    println!("Or source it directly:");
    println!("  @call {}", batch_file.display());

    Ok(())
}

/// Update PATH in parent process environment
pub fn update_parent_path(java_bin: &str) -> Result<()> {
    let new_path = update_java_path(java_bin);
    set_env_var("PATH", &new_path);

    // Generate batch file for PATH update
    let batch_file = generate_env_batch_file("PATH", &new_path, None)?;

    println!();
    println!("To update PATH in your current session, run:");
    println!("  {}", batch_file.display());
    println!("Or source it directly:");
    println!("  @call {}", batch_file.display());

    Ok(())
}

/// Generate a batch file to set environment variables
fn generate_env_batch_file(key: &str, value: &str, java_home: Option<&str>) -> Result<PathBuf> {
    let mut batch_path = env::temp_dir();
    batch_path.push("jv-env.bat");

    let mut content = String::new();
    content.push_str("@echo off\n");
    content.push_str(&format!("echo Setting {} environment variable...\n", key));
    content.push_str(&format!("set {}={}\n", key, value));

    // If we're setting JAVA_HOME, also update PATH
    if key == "JAVA_HOME" {
        let _ = java_home; // Suppress unused warning
        use crate::env::get_env_var;
        content.push_str(&format!("set PATH={};%%JAVA_HOME%%\\bin\n",
            get_env_var("PATH", "")));
    }

    content.push_str("echo Environment variables updated.\n");

    fs::write(&batch_path, content)?;

    Ok(batch_path)
}

/// Generate a complete environment setup batch file
pub fn generate_java_env_batch(java_home: &str, version: &str) -> Result<PathBuf> {
    let mut batch_path = env::temp_dir();
    batch_path.push(format!("jv-java-{}.bat", version));

    let mut content = String::new();
    content.push_str("@echo off\n");
    content.push_str(&format!("echo Setting up Java {} environment...\n", version));
    content.push_str(&format!("set JAVA_HOME={}\n", java_home));
    use crate::env::get_env_var;
    content.push_str(&format!("set PATH={};%%JAVA_HOME%%\\bin\n",
        get_env_var("PATH", "")));

    // Set CLASSPATH for Java 8 and earlier
    if let Ok(major) = version.parse::<u32>() {
        if major <= 8 {
            content.push_str("set CLASSPATH=.;.\n");
        } else {
            content.push_str("set CLASSPATH=\n");
        }
    }

    content.push_str("echo Java environment configured.\n");
    content.push_str("echo JAVA_HOME: %JAVA_HOME%\n");

    fs::write(&batch_path, content)?;

    Ok(batch_path)
}